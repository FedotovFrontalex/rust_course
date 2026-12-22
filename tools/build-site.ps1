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

    В публичной версии скрипт добавляет на каждую страницу описание и канонический адрес
    для поисковых роботов, собирает sitemap.xml и robots.txt и вставляет в каждую страницу
    содержимое файлов site\head-extra.html и site\counter.html, если они есть.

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

# --- 8. Поисковые роботы (только публичная версия) -----------------------------

# Адрес сайта — из book.toml (ключ site-url). Без него шаг пропускается.
$siteUrl = ''
if ($Public -and -not $Serve -and $code -eq 0) {
    $bookToml = Join-Path $site 'book.toml'
    $m = [regex]::Match([System.IO.File]::ReadAllText($bookToml), '(?m)^site-url\s*=\s*"([^"]+)"')
    if ($m.Success) { $siteUrl = $m.Groups[1].Value.TrimEnd('/') + '/' }
}
if ($siteUrl -ne '') {
    # Описание страницы для поиска берётся из плана курса в README.md —
    # текст после имени в строке вида «- **1.1. Название** — описание».
    function Get-PlanText($text) {
        # Ссылки и разметка убираются, длинный текст обрезается по слову.
        $t = $text -replace '\[([^\]]+)\]\([^)]*\)', '$1'
        $t = $t -replace '\*\*|`|__', ''
        $t = ($t -replace '\s+', ' ').Trim()
        if ($t.Length -gt 220) {
            $cut = $t.Substring(0, 220)
            $space = $cut.LastIndexOf(' ')
            if ($space -gt 160) { $cut = $cut.Substring(0, $space) }
            $t = $cut.TrimEnd(',', ';', ':', '.') + '…'
        }
        return $t
    }

    $planTextOf = @{}    # имя из плана («1.1. Название», «Проект») → текст после него
    foreach ($number in $planOf.Keys) {
        foreach ($line in $planOf[$number]) {
            if ($line -match '^- \*\*(.+?)\*\*(.*)$') {
                $name = $Matches[1].TrimEnd(':')    # «**Проект:**» → «Проект»
                $rest = ($Matches[2] -replace '^\s*[—–\-:]+\s*', '').Trim()
                if ($rest -ne '' -and -not $planTextOf.ContainsKey($name)) {
                    $planTextOf[$name] = Get-PlanText $rest
                }
            }
        }
    }

    $describeOf = @{}    # путь страницы на сайте → её описание
    $programLine = [regex]::Match($rootTexts['program.md'], '(?m)^Программа курса: .+$')
    $describeOf['program'] = 'Программа курса «Rust: с нуля до профессионала».'
    if ($programLine.Success) { $describeOf['program'] = $programLine.Value.TrimEnd('.') + '.' }
    $describeOf[''] = 'Как пользоваться сайтом курса «Rust: с нуля до профессионала»: оглавление, поиск, запуск примеров кода прямо на странице.'
    foreach ($book in $books) {
        $moduleTitle = $titleOf[$book.Number]
        if (-not $moduleTitle) { $moduleTitle = "Модуль $($book.Number)" }
        $describeOf["$($book.Dir)/index"] = "$(Get-PlanText $moduleTitle): план модуля, список уроков, проект и экзамен."
        $projectText = $planTextOf['Проект']
        if (-not $projectText) { $projectText = $planTextOf['Проект уровня'] }
        foreach ($page in $book.Pages) {
            switch ($page.Kind) {
                'lesson'  { $text = $planTextOf[$page.Title] }
                'project' { $text = ''; if ($projectText) { $text = "Проект: $projectText" } }
                'exam'    { $text = "Экзамен по модулю «$moduleTitle»: вопросы и практические задачи." }
                'answers' { $text = "Ответы к экзамену по модулю «$moduleTitle» с разбором практических задач." }
                default   { $text = '' }
            }
            if ($text) { $describeOf["$($book.Dir)/$($page.File.BaseName)"] = $text }
        }
    }

    # Свои теги для <head> каждой страницы (например, подтверждение владения сайтом)
    # и счётчик посещений — файлы рядом с book.toml; заполняются вручную.
    $bookOut = Join-Path $site 'book'
    $headAdd = ''
    if (Test-Path (Join-Path $site 'head-extra.html')) {
        $headAdd = [System.IO.File]::ReadAllText((Join-Path $site 'head-extra.html')).TrimEnd() + "`n"
    }
    $bodyAdd = ''
    if (Test-Path (Join-Path $site 'counter.html')) {
        $bodyAdd = [System.IO.File]::ReadAllText((Join-Path $site 'counter.html')).TrimEnd() + "`n"
    }
    $noindexPages = 'toc.html', '404.html'
    $listed = New-Object System.Collections.Generic.List[string]    # адреса страниц для sitemap.xml
    # mdBook переносит в сайт только материалы из site\src, а файлы рядом с book.toml
    # в сайт не попадают. Счётчик и свои теги для <head> уже вставлены в страницы;
    # остальные (подтверждение владения сайтом: yandex_…html) скрипт копирует
    # в корень сайта как есть и в карту сайта не вносит.
    foreach ($extra in (Get-ChildItem $site -File -Filter '*.html')) {
        if ($extra.Name -ne 'counter.html' -and $extra.Name -ne 'head-extra.html') {
            Copy-Item $extra.FullName (Join-Path $bookOut $extra.Name) -Force
        }
    }
    foreach ($file in (Get-ChildItem $bookOut -Recurse -File -Filter '*.html')) {
        $rel = $file.FullName.Substring($bookOut.Length).TrimStart('\', '/').Replace('\', '/')
        if ($rel -eq 'print.html' -or (Test-Path (Join-Path $site $rel))) { continue }
        $html = [System.IO.File]::ReadAllText($file.FullName)
        # Без «.html» — так выглядит адрес страницы: m01-basics/01-variables; для главной — пусто.
        # Главная (index.html) — копия первой страницы оглавления (intro.html): адрес у них один.
        $key = $rel.Substring(0, $rel.Length - 5)
        if ($rel -eq 'index.html' -or $rel -eq 'intro.html') { $key = '' }
        $add = $headAdd
        if ($noindexPages -contains $rel) {
            $add += "<meta name=`"robots`" content=`"noindex, follow`">`n"
        }
        else {
            $url = $siteUrl + $key
            if ($describeOf.ContainsKey($key)) {
                # У mdBook описание одно на все страницы — заменяем описанием страницы.
                $desc = [System.Net.WebUtility]::HtmlEncode($describeOf[$key])
                $marker = '<meta name="description" content="'
                $i = $html.IndexOf($marker, [System.StringComparison]::Ordinal)
                if ($i -ge 0) {
                    $j = $html.IndexOf('"', $i + $marker.Length, [System.StringComparison]::Ordinal)
                    $html = $html.Substring(0, $i + $marker.Length) + $desc + $html.Substring($j)
                }
                $add += "<meta property=`"og:description`" content=`"$desc`">`n"
            }
            $title = [regex]::Match($html, '<title>([^<]*)</title>').Groups[1].Value
            $add += "<link rel=`"canonical`" href=`"$url`">`n<meta property=`"og:type`" content=`"website`">`n"
            $add += "<meta property=`"og:url`" content=`"$url`">`n<meta property=`"og:title`" content=`"$title`">`n"
            if (-not $listed.Contains($url)) { $listed.Add($url) }
            if ($bodyAdd -ne '') { $html = $html.Replace('</body>', $bodyAdd + '</body>') }
        }
        $html = $html.Replace('</head>', $add + '</head>')
        Write-Text $file.FullName $html
    }

    $xml = New-Object System.Text.StringBuilder
    [void]$xml.Append("<?xml version=`"1.0`" encoding=`"UTF-8`"?>`n<urlset xmlns=`"http://www.sitemaps.org/schemas/sitemap/0.9`">`n")
    foreach ($url in ($listed | Sort-Object)) {
        [void]$xml.Append("  <url><loc>$([System.Net.WebUtility]::HtmlEncode($url))</loc></url>`n")
    }
    [void]$xml.Append("</urlset>`n")
    Write-Text (Join-Path $bookOut 'sitemap.xml') $xml.ToString()
    # Версия для печати повторяет все страницы — поисковикам её читать незачем.
    Write-Text (Join-Path $bookOut 'robots.txt') ((@(
            '# Курс «Rust: с нуля до профессионала»'
            'User-agent: *'
            'Allow: /'
            'Disallow: /print.html'
            ''
            "Sitemap: ${siteUrl}sitemap.xml"
        ) -join "`n") + "`n")
    Write-Host "Для поисковых роботов: описания, канонические адреса, $($listed.Count) страниц в sitemap.xml."
}
if ($code -ne 0 -and -not [Console]::IsInputRedirected) {
    Write-Host ''
    Write-Host 'Сайт не собрался или не запустился. Текст ошибки — выше.' -ForegroundColor Red
    Write-Host 'Нажмите любую клавишу, чтобы закрыть окно.'
    [Console]::ReadKey($true) | Out-Null
}
exit $code
