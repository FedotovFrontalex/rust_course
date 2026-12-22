<#
.SYNOPSIS
    Сборка сайта курса.

.DESCRIPTION
    Собирает сайт из Markdown-файлов курса:
      1. копирует в site\src готовые материалы (неоконченные пропускает);
      2. составляет страницу каждого модуля и оглавление SUMMARY.md;
      3. запускает mdBook.

    Без параметров сайт собирается в site\book — его открывает файл site\book\index.html.
    С -Serve запускается локальный сервер, с -Open браузер открывается сам.

    С -Public собирается публичная версия: без служебных страниц (PROGRESS.md и AUTHORING.md).
    Ссылки на них ведут в репозиторий курса — его адрес передаётся параметром -RepositoryUrl.
    Так собирает .github/workflows/pages.yml.

    Файлы в site\src, кроме intro.md, при каждом запуске создаются заново — править их не нужно.
    Исходники сайта: site\book.toml, site\custom.css, site\src\intro.md.

    Что скрипт меняет в тексте копий (сами файлы курса не трогает):
      - выделения «> **Совет.** …» превращает в цветные блоки;
      - запускаемые примеры на Rust помечает как редактируемые;
      - ссылки на ещё не написанные материалы превращает в текст «(готовится)»;
      - ссылки на папки и файлы практики превращает в обычный текст;
      - ссылку на README.md ведёт на страницу программы курса.
#>
param(
    [switch]$Serve,
    [switch]$Open,
    [int]$Port = 3000,
    # Публичная версия сайта: без служебных страниц (PROGRESS.md и AUTHORING.md).
    [switch]$Public,
    # Адрес репозитория курса, например https://github.com/user/repo. В публичной версии
    # ссылки на служебные страницы ведут на файл в репозитории.
    [string]$RepositoryUrl = ''
)

$ErrorActionPreference = 'Stop'
if ([Console]::IsOutputRedirected) {
    try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch { }
}

$root     = Split-Path -Parent $PSScriptRoot
$site     = Join-Path $root 'site'
$src      = Join-Path $site 'src'
$mdbook   = Join-Path $root 'tools\mdbook\mdbook.exe'
$utf8     = New-Object System.Text.UTF8Encoding $false
$hasIntro = Test-Path (Join-Path $src 'intro.md')

if (-not (Test-Path $mdbook)) {
    throw "Не найден генератор сайта: $mdbook"
}
if (-not (Test-Path (Join-Path $site 'book.toml'))) {
    throw "Не найден файл настройки сайта: $site\book.toml"
}

function Write-Text($path, $text) {
    [System.IO.File]::WriteAllText($path, ($text -replace "`r`n", "`n"), $utf8)
}

# --- 1. Очистить в site\src всё, что создаёт этот скрипт ----------------------

New-Item -ItemType Directory -Force $src | Out-Null
Get-ChildItem $src -Directory -Filter 'm*' | Remove-Item -Recurse -Force
foreach ($name in 'SUMMARY.md', 'program.md', 'PROGRESS.md', 'AUTHORING.md') {
    $path = Join-Path $src $name
    if (Test-Path $path) { Remove-Item $path -Force }
}

# --- 2. Уровни, модули и план каждого модуля — из README.md --------------------

$levelOf = @{}    # номер модуля → заголовок уровня
$titleOf = @{}    # номер модуля → «Модуль N. Название»
$planOf = @{}     # номер модуля → строки раздела модуля в README
$level = ''
$current = $null
$plan = New-Object System.Collections.Generic.List[string]
foreach ($line in [System.IO.File]::ReadAllLines((Join-Path $root 'README.md'))) {
    if ($line -match '^### (Модуль (\d+)\. .+) \(\d+ [^)]+\)$') {
        if ($null -ne $current) { $planOf[$current] = @($plan) }
        $current = [int]$Matches[2]
        $titleOf[$current] = $Matches[1]
        $levelOf[$current] = $level
        $plan.Clear()
    }
    else {
        if ($line -match '^#{1,3} ') {
            if ($null -ne $current) { $planOf[$current] = @($plan) }
            $current = $null
        }
        if ($line -match '^## (Уровень \d+\. .+)$') { $level = $Matches[1] }
        elseif ($null -ne $current) { $plan.Add($line) }
    }
}
if ($null -ne $current) { $planOf[$current] = @($plan) }

# --- 3. Собрать готовые страницы ----------------------------------------------

# $sitePathOf: полный путь исходника (в нижнем регистре) → путь страницы внутри сайта.
# По этой таблице определяется, какие ссылки на сайте будут работать.
$sitePathOf = @{}
$books = @()     # модули по порядку: @{ Dir; Number; Pages }
foreach ($dir in (Get-ChildItem $root -Directory | Where-Object { $_.Name -match '^m\d{2}-' } | Sort-Object Name)) {
    $number = [int]$dir.Name.Substring(1, 2)
    $found = @()
    foreach ($file in (Get-ChildItem $dir.FullName -File -Filter '*.md')) {
        $text = [System.IO.File]::ReadAllText($file.FullName) -replace "`r`n", "`n"

        $kind = 'other'
        if ($file.Name -match '^\d\d-') { $kind = 'lesson' }
        elseif ($file.BaseName -eq 'project') { $kind = 'project' }
        elseif ($file.BaseName -eq 'exam') { $kind = 'exam' }
        elseif ($file.BaseName -eq 'exam-answers') { $kind = 'answers' }

        # Материал готов, когда в нём нет маркера «<!-- ДАЛЬШЕ -->»,
        # а урок — когда в нём есть раздел «## Итоги».
        $ready = $text -cnotmatch '<!-- ДАЛЬШЕ'
        if ($kind -eq 'lesson' -and $text -notmatch '(?m)^## Итоги') { $ready = $false }
        if (-not $ready) {
            Write-Host "Пропущен (не дописан): $($dir.Name)\$($file.Name)"
            continue
        }

        $title = $file.BaseName
        if ($text -match '(?m)^# (.+)$') { $title = $Matches[1].Trim() }
        $menu = $title
        if ($kind -eq 'project') {
            $menu = 'Проект'
            if ($title -match '«(.+)»') { $menu = "Проект «$($Matches[1])»" }
        }
        elseif ($kind -eq 'exam') { $menu = 'Экзамен' }
        elseif ($kind -eq 'answers') { $menu = 'Ответы к экзамену' }

        $order = 0
        if ($kind -eq 'project') { $order = 1 }
        elseif ($kind -eq 'exam') { $order = 2 }
        elseif ($kind -eq 'answers') { $order = 3 }
        elseif ($kind -eq 'other') { $order = 4 }

        $found += [pscustomobject]@{
            File = $file; Text = $text; Kind = $kind; Title = $title; Menu = $menu; Order = $order
        }
    }
    if ($found.Count -eq 0) { continue }
    $sorted = @($found | Sort-Object Order, { $_.File.Name })
    foreach ($page in $sorted) {
        $sitePathOf[$page.File.FullName.ToLower()] = "$($dir.Name)/$($page.File.Name)"
    }
    $books += ,@{ Dir = $dir.Name; Number = $number; Pages = $sorted }
}

# Материалы в корне папки курса. README.md на сайте называется program.md:
# имя index.html mdBook отдаёт первой странице оглавления.
$rootTexts = @{}
$repoPathOf = @{}   # путь исходника в нижнем регистре → путь файла в репозитории курса
$RepositoryUrl = $RepositoryUrl.TrimEnd('/')
foreach ($item in @(
        @{ Source = 'README.md';    Name = 'program.md' }
        @{ Source = 'PROGRESS.md';  Name = 'PROGRESS.md' }
        @{ Source = 'AUTHORING.md'; Name = 'AUTHORING.md' })) {
    $path = Join-Path $root $item.Source
    if (-not (Test-Path $path)) { continue }
    if ($Public -and $item.Source -ne 'README.md') {
        # Служебные страницы входят только в локальную версию сайта.
        $repoPathOf[$path.ToLower()] = $item.Source
        continue
    }
    $rootTexts[$item.Name] = [System.IO.File]::ReadAllText($path) -replace "`r`n", "`n"
    $sitePathOf[$path.ToLower()] = $item.Name
}
if ($hasIntro) { $sitePathOf[(Join-Path $src 'intro.md').ToLower()] = 'intro.md' }

# --- 4. Преобразования текста для сайта ---------------------------------------

$admonitionOf = @{
    'Совет'                  = 'TIP'
    'Частая ошибка'          = 'WARNING'
    'Запомните'              = 'IMPORTANT'
    'Внимание'               = 'WARNING'
    'Обратите внимание'      = 'IMPORTANT'
    'Проверка кода отложена' = 'WARNING'
}

function Get-Admonition($label) {
    if ($admonitionOf.ContainsKey($label)) { return $admonitionOf[$label] }
    $lower = $label.ToLower()
    if ($lower -match '^совет|^подсказка') { return 'TIP' }
    if ($lower -match 'ошибк|внимание|осторожно') { return 'WARNING' }
    if ($lower -match '^запомните|^важно') { return 'IMPORTANT' }
    return 'NOTE'
}

function Convert-Page($text, $pageDir) {
    # Внутри блоков кода (между ``` … ```) текст не меняется.
    $out = New-Object System.Collections.Generic.List[string]
    $fence = ''      # открывающий маркер текущего блока кода, например ```
    $afterBlank = $true
    foreach ($line in ($text -split "`n")) {
        if ($fence -eq '') {
            if ($line -match '^(\s*)(`{3,}|~{3,})(.*)$') {
                $indent = $Matches[1]
                $fence = $Matches[2]
                $info = $Matches[3].Trim()
                # Запускаемые примеры на Rust можно править прямо на странице.
                if ($info -match '^rust$|^rust,' -and $info -notmatch 'ignore|no_run|noplayground|editable') {
                    $line = $indent + $fence + $info + ',editable'
                }
                $out.Add($line)
                $afterBlank = $false
                continue
            }
        }
        elseif ($line -match ('^\s*' + [regex]::Escape($fence.Substring(0, 1)) + '{' + $fence.Length + ',}\s*$')) {
            $fence = ''
            $out.Add($line)
            $afterBlank = $false
            continue
        }
        if ($fence -eq '') {
            # Выделение «> **Метка.** текст» → цветной блок: тип отдельной строкой над ним,
            # а метка остаётся в тексте (mdBook понимает только «> [!ТИП]» без заголовка).
            if ($afterBlank -and $line -match '^> \*\*([^*]+)\.\*\*') {
                $out.Add('> [!' + (Get-Admonition $Matches[1]) + ']')
            }
            # Ссылки: работающие остаются (или исправляются), остальные становятся текстом.
            $line = [regex]::Replace($line, '\[(?<text>[^\]]+)\]\((?<path>[^)\s:#]+)(?<anchor>#[^)\s)]*)?\)', {
                param($m)
                $target = $m.Groups['path'].Value
                if ($target -match '^[a-z][a-z0-9+.-]*:' -or $target.StartsWith('/')) { return $m.Value }
                $full = [System.IO.Path]::GetFullPath((Join-Path $pageDir $target)).ToLower()
                if (-not $sitePathOf.ContainsKey($full)) {
                    $label = $m.Groups['text'].Value
                    # Страница, которой нет в публичной версии, лежит в репозитории курса.
                    if ($repoPathOf.ContainsKey($full) -and $RepositoryUrl -ne '') {
                        return '[' + $label + '](' + $RepositoryUrl + '/blob/HEAD/' + $repoPathOf[$full] + ')'
                    }
                    if ($target -match '\.md$') { return "*$label* (готовится)" }
                    return '`' + $label + '`'
                }
                $expected = $sitePathOf[$full]
                if ($pageDir -ne $root) { $expected = '../' + $expected }
                if ($target -eq $expected) { return $m.Value }
                return '[' + $m.Groups['text'].Value + '](' + $expected + $m.Groups['anchor'].Value + ')'
            })
        }
        $out.Add($line)
        $afterBlank = ($line -eq '')
    }
    return ($out -join "`n")
}

# Страница модуля: план из README, где написанные материалы стали ссылками.
function New-ModulePage($book) {
    $byTitle = @{}
    $project = $null
    $exam = $null
    $answers = $null
    $written = 0
    foreach ($page in $book.Pages) {
        $byTitle[$page.Title] = $page
        if ($page.Kind -eq 'project') { $project = $page }
        elseif ($page.Kind -eq 'exam') { $exam = $page }
        elseif ($page.Kind -eq 'answers') { $answers = $page }
        elseif ($page.Kind -eq 'lesson') { $written++ }
    }
    $title = $titleOf[$book.Number]
    if (-not $title) { $title = "Модуль $($book.Number)" }
    $out = New-Object System.Collections.Generic.List[string]
    $out.Add("# $title")
    $out.Add('')
    $planned = 0
    if ($planOf.ContainsKey($book.Number)) {
        foreach ($line in $planOf[$book.Number]) {
            if ($line -match '^- \*\*(.+?)\*\*(.*)$') {
                $name = $Matches[1].Trim()
                $rest = $Matches[2]
                if ($name -match '^Проект') {
                    $name = $name.TrimEnd(':')
                    $description = ($rest -replace '^[:：]\s*', '').Trim().TrimEnd('.')
                    if ($project) { $line = "- **${name}:** [$description]($($project.File.Name))" }
                    else { $line = "- **${name}:** $description *(готовится)*" }
                }
                elseif ($name -match '^\d+\.\d+\. ') {
                    $planned++
                    if ($byTitle.ContainsKey($name)) { $line = "- [**$name**]($($byTitle[$name].File.Name))$rest" }
                    else { $line = "- **$name**$rest *(готовится)*" }
                }
            }
            $out.Add($line)
        }
    }
    while ($out.Count -gt 2 -and $out[$out.Count - 1] -eq '') { $out.RemoveAt($out.Count - 1) }
    if ($exam) {
        $line = "- **Экзамен:** [вопросы и задачи]($($exam.File.Name))"
        if ($answers) { $line += ", [ответы]($($answers.File.Name))" }
        $out.Add($line)
    }
    else {
        $out.Add('- **Экзамен:** вопросы и практические задачи *(готовится)*')
    }
    if ($planned -gt 0) {
        $out.Add('')
        if ($written -lt $planned) { $out.Add("Написано уроков: $written из $planned, остальные готовятся.") }
        else { $out.Add("Написано уроков: $written из $planned.") }
    }
    if ($written -gt 0) {
        $out.Add('')
        $out.Add('Задачи к урокам лежат в папке `practice` этого модуля. Как с ними работать — описано в разделе «Практика» каждого урока.')
    }
    $out.Add('')
    return ($out -join "`n")
}

# --- 5. Записать копии в site\src ---------------------------------------------

foreach ($book in $books) {
    $targetDir = Join-Path $src $book.Dir
    New-Item -ItemType Directory -Force $targetDir | Out-Null
    foreach ($page in $book.Pages) {
        Write-Text (Join-Path $targetDir $page.File.Name) (Convert-Page $page.Text $page.File.DirectoryName)
    }
    Write-Text (Join-Path $targetDir 'index.md') (New-ModulePage $book)
}
foreach ($name in @($rootTexts.Keys)) {
    Write-Text (Join-Path $src $name) (Convert-Page $rootTexts[$name] $root)
}

# --- 6. Оглавление ------------------------------------------------------------

$menuOf = @{
    'program.md'   = 'Программа курса'
    'PROGRESS.md'  = 'Прогресс создания курса'
    'AUTHORING.md' = 'Руководство автора'
}
$lines = New-Object System.Collections.Generic.List[string]
$lines.Add('# С чего начать')
$lines.Add('')
if ($hasIntro) { $lines.Add('- [Как пользоваться сайтом](intro.md)') }
foreach ($name in 'program.md', 'PROGRESS.md', 'AUTHORING.md') {
    if ($rootTexts.ContainsKey($name)) { $lines.Add("- [$($menuOf[$name])]($name)") }
}
$lastLevel = $null
$lessonCount = 0
foreach ($book in $books) {
    $levelTitle = $levelOf[$book.Number]
    if ($levelTitle -ne $lastLevel) {
        $lines.Add('')
        if (-not $levelTitle) { $levelTitle = "Модуль $($book.Number)" }
        $lines.Add("# $levelTitle")
        $lastLevel = $levelTitle
    }
    $lines.Add('')
    $title = $titleOf[$book.Number]
    if (-not $title) { $title = "Модуль $($book.Number)" }
    $lines.Add("- [$title]($($book.Dir)/index.md)")
    foreach ($page in $book.Pages) {
        $lines.Add("    - [$($page.Menu)]($($book.Dir)/$($page.File.Name))")
        if ($page.Kind -eq 'lesson') { $lessonCount++ }
    }
}
$lines.Add('')
Write-Text (Join-Path $src 'SUMMARY.md') ($lines -join "`n")

Write-Host "Материалов для сайта: уроков — $lessonCount, модулей — $($books.Count), всего страниц — $($sitePathOf.Count)."

if ($Serve) {
    # Если стандартный порт занят другой программой, берём следующий свободный.
    # Сервер может занять порт и по IPv4, и по IPv6, поэтому проверяем оба адреса.
    $addresses = @([System.Net.IPAddress]::Loopback)
    try {
        $probe = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::IPv6Loopback, 0)
        $probe.Start()
        $probe.Stop()
        $addresses += [System.Net.IPAddress]::IPv6Loopback
    }
    catch { }
    $busy = $true
    while ($busy) {
        $busy = $false
        foreach ($address in $addresses) {
            $listener = $null
            try {
                $listener = [System.Net.Sockets.TcpListener]::new($address, $Port)
                $listener.Start()
            }
            catch { $busy = $true }
            finally { if ($listener) { $listener.Stop() } }
        }
        if ($busy) { $Port++ }
    }
}

# --- 7. mdBook ----------------------------------------------------------------

# mdBook пишет журнал в поток ошибок; в Windows PowerShell 5.1 при строгом режиме
# ошибок это остановило бы скрипт, поэтому на время запуска режим смягчаем.
$ErrorActionPreference = 'Continue'
Push-Location $root
try {
    if ($Serve) {
        $mdArgs = @('serve', $site, '--port', "$Port")
        if ($Open) { $mdArgs += '--open' }
        Write-Host "Сайт откроется по адресу http://localhost:$Port"
        Write-Host 'Пока вы читаете, это окно должно оставаться открытым. Остановка — Ctrl+C или закрытие окна.'
        & $mdbook @mdArgs 2>&1 | ForEach-Object { "$_" }
    }
    else {
        & $mdbook build $site 2>&1 | ForEach-Object { "$_" }
    }
    $code = $LASTEXITCODE
}
finally {
    Pop-Location
    $ErrorActionPreference = 'Stop'
}
if ($code -ne 0 -and -not [Console]::IsInputRedirected) {
    Write-Host ''
    Write-Host 'Сайт не собрался или не запустился. Текст ошибки — выше.' -ForegroundColor Red
    Write-Host 'Нажмите любую клавишу, чтобы закрыть окно.'
    [Console]::ReadKey($true) | Out-Null
}
exit $code
