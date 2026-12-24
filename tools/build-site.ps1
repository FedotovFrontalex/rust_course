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

    С -Public собирается публичная версия: без служебных страниц (PROGRESS.md и AUTHORING.md),
    без счёта написанных уроков и без отсылок к папкам курса — где лежат задачи, тесты и решения.
    Читатель публичного сайта получает задачи на странице урока и в архиве модуля;
    папки курса ему недоступны.
    Так собирает .github/workflows/pages.yml.

    В публичной версии скрипт добавляет на каждую страницу описание и канонический адрес
    для поисковых роботов, собирает sitemap.xml и robots.txt и вставляет в каждую страницу
    содержимое файлов site\head-extra.html и site\counter.html, если они есть.

    Файлы в site\src, кроме intro.md, при каждом запуске создаются заново — править их не нужно.
    Исходники сайта: site\book.toml, site\custom.css, site\course.js, site\src\intro.md.

    Что скрипт меняет в тексте копий (сами файлы курса не трогает):
      - выделения «> **Совет.** …» превращает в цветные блоки;
      - запускаемые примеры на Rust помечает как редактируемые;
      - ссылки на ещё не написанные материалы превращает в текст «(готовится)»;
      - ссылки на папки и файлы практики превращает в обычный текст;
      - ссылку на README.md ведёт на страницу программы курса.

    В публичной версии дополнительно убираются абзацы с отсылками к папкам курса (какие —
    описано у $courseFolder). Абзац без первого предложения уходит целиком: без него остальное
    повисает. Отдельные абзацы, где отсылка нужна для постановки задачи, переформулируются —
    список $publicRewrite. Сами уроки при этом не меняются.

    Что скрипт добавляет от себя (в обеих версиях, если не сказано иное):
      - в раздел практики урока и экзамена — заготовку задач; у уроков из site\practice-check.txt
        к ней подключаются тесты и кнопка «Проверить» (код уходит на Rust Playground),
        проверенные эталонные решения встают под спойлер после каждой задачи;
      - ответы на тест урока и ответы к экзамену — на одной странице с вопросами, скрыты
        до прохождения теста (открывает site\course.js); страница ответов к экзамену
        в публичной версии превращается в заметку-переход;
      - оценку времени урока в шапке («≈ 40 минут») и блоки «Если застряли» на страницах
        модулей — из одноимённых строк плана в README.md;
      - архивы задач (заготовки и тесты без решений) в site\src\downloads — по одному на модуль
        и на весь курс; только для модулей, чьи решения проверены (tools\practice-check.py).
#>
param(
    [switch]$Serve,
    [switch]$Open,
    [int]$Port = 3000,
    # Публичная версия сайта: без служебных страниц и отсылок к папкам курса.
    [switch]$Public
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
foreach ($item in @(
        @{ Source = 'README.md';    Name = 'program.md' }
        @{ Source = 'PROGRESS.md';  Name = 'PROGRESS.md' }
        @{ Source = 'AUTHORING.md'; Name = 'AUTHORING.md' })) {
    $path = Join-Path $root $item.Source
    if (-not (Test-Path $path)) { continue }
    if ($Public -and $item.Source -ne 'README.md') {
        # Служебные страницы входят только в локальную версию сайта.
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

# Отсылки к устройству папок курса: где лежат задачи, тесты и решения, откуда их запускать.
# В публичной версии абзацы с ними уходят: читатель работает с текстом урока, а не с файлами курса.
# Имена подобраны точно: «Прогресс», `ProgressBar`, `README.md` проекта, `wasm32-…/` — обычный текст уроков.
$coursePath = ('(?<![\w-])practice(?![\w-])|(?<![\w-])m\d\d-[a-z0-9-]+/|src/lesson_|(?<![\w])lesson_\d\d/|lesson_\d\d(_[a-z0-9_]+)?\.rs|' +
               'src/solutions|solutions::|solutions/lesson|src/exam\b|tests/lesson_|(?<![\w/])project/|--features solutions|' +
               'AUTHORING(\.md)?|PROGRESS\.md|папк\w*\s+(модуля|курса|практикума|`m\d\d|`project`|`practice`)')
# Слова, которые в тексте курса означают то же самое: практикум, файл задач, заглушки `todo!()`.
$courseWord = ('практикум|(?<!читает )файл\w*\s+(с\s+)?задач|основном крейте|замен\w*\s+`todo!\(\)`|`todo!\(\)` и комментарии|' +
               'стоит `todo!\(\)`|уже написаны за вас|уже указан в объявлении|уже готово\.?$|уже разложены|лежат в одном (модуле|файле)|' +
               'руководств\w* автора')
$courseFolder = $coursePath + '|' + $courseWord

# То же внутри раздела «## Практика»: заготовки и заглушки, из которых начинается решение в файлах курса.
$courseStub = 'заготовк|заглушк'

# Предложения, где файлы практики — предмет объяснения, а не отсылка «где лежит»: остаются.
$keepCourseFolders = @(
    'Без атрибута модуль'                      # урок 8.2: где Rust ищет модуль tests
    'Модуль `lesson_02` лежит в файле'         # урок 8.2: пример устройства файлов
    'Файл `lesson_02.rs` становится'
    '- `src/lesson_01_tests.rs:6:5`'           # урок 1.7: как читать вывод cargo test
    'Напишите вместо него обобщённую функцию'  # урок 14.6: формулировка задачи
)

# Абзацы, которые в публичной версии переформулируются, а не убираются: постановка задачи
# опирается на файлы курса, и без абзаца читатель не поймёт, что делать.
# Правила с Rx — регулярные выражения для всех страниц (данность задач переформулируется
# как «дано заранее»); без Rx — точный текст одной страницы, он должен встречаться в ней
# ровно один раз. Если текст урока изменился, сборка публичной версии предупреждает об этом
# и применяет к абзацу общее правило.
$publicRewrite = @(
    @{ Rx = $true; From = '\s?\((?:дан[аоы]?|задан[аоы]?) в файле задач\)'; To = '' }
    @{ Rx = $true; From = '\b(дан[аоы]?) в файле задач'; To = '$1 заранее' }
    @{ Rx = $true; From = 'уже описан[аоы]? в файле задач'; To = 'уже описана заранее' }
    @{ Rx = $true; From = 'константу из файла задач'; To = 'данную константу' }
    @{ Rx = $true; From = ' (?:в|из) файла задач'; To = '' }
    @{ Rx = $true; From = 'в файле `exam-answers\.md`'; To = 'на странице «Ответы к экзамену»' }
    @{ Rx = $true; From = '(?m)^Открывайте этот файл после того'; To = 'Открывайте эту страницу после того' }
    # «В файле есть …» в начале предложения — с новой строки или после жирного имени задачи.
    @{ Rx = $true; From = '(?<![\w`»"„])В файле уже есть '; To = 'Даны заранее: ' }
    @{ Rx = $true; From = '(?<![\w`»"„])В файле есть '; To = 'Дано заранее: ' }
    @{ Rx = $true; From = '(?<![\w`»"„])В файле (?:уже )?объявлен(?<g>а|о|ы)? '; To = 'Дан${g} заранее: ' }
    @{ Rx = $true; From = '(?:уже )?(?:объявлен|описан)(?<g>а|о|ы)? в файле'; To = 'дан${g} заранее' }
    @{ Rx = $true; From = '(?<![\w`»"„])В заготовке '; To = '' }
    @{ Rx = $true; From = '(?<![\w`»"„])В файле с задачами уже описаны '; To = 'Задачи опираются на ' }
    @{ Rx = $true; From = '\(она\) уже в файле с реализацией'; To = '(с реализацией' }
    # Стартовые уроки и команды с фильтром по имени файла курса.
    @{ Rx = $true; From = '(?<![\w`»"„])В этом уроке нет файлов с автотестами: з'; To = 'З' }
    @{ Rx = $true; From = ' (miri test|expand) lesson_\d\d'; To = ' $1' }
    @{ Rx = $true; From = 'уже стоят в файле'; To = 'даны заранее' }

    # Проект модуля 0: шесть сломанных программ читатель создаёт сам из кода этапов.
    @{ Page = 'm00-start/project.md'; From = 'В папке `m00-start/practice` лежит проект с шестью небольшими программами. Каждая сломана по-своему, а в комментарии в начале файла сказано, что она должна вывести.'; To = 'Проект — шесть небольших программ. Каждая сломана по-своему; код и что должно получиться — на этапе этой программы ниже.' }
    @{ Page = 'm00-start/project.md'; From = '1. Откройте папку `m00-start/practice` в терминале и в VS Code.'; To = '1. Создайте проект командой `cargo new fix` и откройте его в терминале и в VS Code.' }
    @{ Page = 'm00-start/project.md'; From = '2. Программы лежат в папке `src/bin/`: от `fix_01.rs` до `fix_06.rs`.'; To = '2. Создайте в папке `src/bin/` шесть файлов — от `fix_01.rs` до `fix_06.rs` — и перенесите в каждый сломанный код с этапа этой программы.' }
    @{ Page = 'm00-start/project.md'; From = '3. Прочитайте комментарий в начале файла — там сказано, что должно быть на экране.'; To = '3. Прочитайте на этапе этой программы, что она должна вывести.' }
    @{ Page = 'm00-start/project.md'; From = 'выполните в папке `practice` три команды.'; To = 'выполните три команды.' }
    @{ Page = 'm00-start/project.md'; From = 'когда её вывод совпадает с комментарием, а ошибок'; To = 'когда её вывод совпадает с ожидаемым, а ошибок' }
    @{ Page = 'm00-start/project.md'; From = 'печатает то, что заявлено в её комментарии.'; To = 'печатает то, что заявлено на её этапе.' }
    # Уроки, где задачи опираются на файлы курса.
    @{ Page = 'm01-basics/01-variables.md'; From = 'Так выглядит задача. Запустите `cargo test lesson_01`: тесты к задаче будут красными. Впишите нужную строку вместо комментария — тесты станут зелёными.'; To = 'Так выглядит задача. Впишите нужную строку вместо `todo!()` и комментария — и проверьте результат тестом.' }
    @{ Page = 'm01-basics/04-functions.md'; From = 'С этого урока вы сами пишете тело функции целиком: вместо `todo!()` нужно вписать код, который возвращает нужное значение.'; To = 'С этого урока вы сами пишете тело функции целиком: код, который возвращает нужное значение.' }
    @{ Page = 'm12-asynchronous/09-reliability.md'; From = 'Тесты этого урока идут с остановленным временем: они мгновенны и не зависят от загрузки машины.'; To = 'Тесты к этим задачам идут с остановленным временем (`tokio::time::pause`): они мгновенны и не зависят от загрузки машины.' }
    @{ Page = 'm14-macros/04-derive-builder.md'; From = 'Первая команда проверяет задачи 1–4, вторая — все пять, и её запускают, когда задача 5 решена.'; To = '' }
    @{ Page = 'm14-macros/05-attribute-macros.md'; From = 'Первая команда проверяет задачи 1–4, вторая — все пять, и её запускают, когда задача 5 решена.'; To = '' }
    @{ Page = 'm10-testing-quality/01-test-pyramid.md'; From = 'Тесты к ним уже написаны и устроены по правилам урока: классы эквивалентности и обе стороны каждой границы. Прочитайте их — это образец того, как проверяются условия.'; To = 'Тесты к ним напишите по правилам урока: классы эквивалентности и обе стороны каждой границы.' }
    @{ Page = 'm10-testing-quality/02-integration-tests.md'; From = 'Структура уже объявлена, заполнить нужно методы:'; To = 'Структура дана заранее, заполнить нужно её методы:' }
    @{ Page = 'm01-basics/08-code-style.md'; From = ' — так сделано в заготовках задач этого курса, чтобы `todo!()` не сыпал предупреждениями.'; To = '.' }
    @{ Page = 'm01-basics/08-code-style.md'; From = 'Функции в файле уже работают, но написаны небрежно.'; To = 'Функции в задачах уже работают, но написаны небрежно.' }
    @{ Page = 'm03-structs-enums/06-unit-tests.md'; From = 'В задачах 1–3 тесты уже написаны в файле `lesson_06_tests.rs`, а функции содержат ошибки: найдите ошибки, пока тесты не станут зелёными. В задачах 4–5 функции верны — тесты к ним должны написать вы, в файле `lesson_06_tasks.rs`.'; To = 'В задачах 1–3 даны тесты и функции с ошибками: найдите ошибки, пока тесты не станут зелёными. В задачах 4–5 функции верны — тесты к ним напишите вы сами.' }
    @{ Page = 'm03-structs-enums/06-unit-tests.md'; From = 'В файле `lesson_06_tasks.rs` допишите тест:'; To = 'Допишите тест:' }
    @{ Page = 'm05-generics-traits/03-standard-traits.md'; From = 'Сигнатура метода уже стоит в файле:'; To = 'Сигнатура метода дана заранее:' }
    @{ Page = 'm05-generics-traits/06-custom-errors.md'; From = 'Блок `impl std::error::Error for MathError {}` уже стоит в файле: как только'; To = 'Добавьте блок `impl std::error::Error for MathError {}`: как только' }
    @{ Page = 'm09-advanced-traits/exam-answers.md'; From = 'уже стоит в заготовке — без него'; To = 'обязательное — без него' }
    @{ Page = 'm17-backend/01-axum.md'; From = 'их вызывают с экстракторами напрямую, что и делает практикум этого урока.'; To = 'их вызывают с экстракторами напрямую.' }
    @{ Page = 'm10-testing-quality/03-isolation.md'; From = ' Прочитайте их: это образец ожиданий — условий на аргументы, числа вызовов и отказов.'; To = '' }
    @{ Page = 'm10-testing-quality/04-property-testing.md'; From = ' Прочитайте их: каждое свойство сформулировано на языке задачи, без повторения реализации.'; To = '' }
    @{ Page = 'm10-testing-quality/05-benchmarks.md'; From = 'В файле с задачами уже лежат медленные эталонные реализации. Написать нужно быстрые версии — они обязаны давать тот же результат, что эталоны, на любых входах. Тесты (`src/lesson_05_tests.rs`) сверяют каждую версию с её эталоном. Бенчмарки лежат в файле `benches/lesson_05.rs`: они измеряют эталон и вашу версию на одних и тех же данных.'; To = 'К каждой задаче дан медленный эталон — та же функция, написанная «в лоб». Написать нужно быстрые версии — они обязаны давать тот же результат, что эталоны, на любых входах. Скорость эталона и своей версии сравнивайте бенчмарками Criterion.' }
    @{ Page = 'm11-concurrency/07-data-parallelism.md'; From = 'В заготовках нет строк `use`: начните с'; To = 'Начните с' }
    @{ Page = 'm12-asynchronous/02-async-await.md'; From = 'Типаж `Future` подключён в файле строкой'; To = 'Подключите типаж `Future` строкой' }
    @{ Page = 'm12-asynchronous/07-under-the-hood.md'; From = 'В файле есть структура `Countdown` с полями `left` и `spent` и заготовка `impl Future for Countdown`.'; To = 'Структура `Countdown` с полями `left` и `spent` дана заранее; блок `impl Future for Countdown` напишите сами.' }
    @{ Page = 'm12-asynchronous/08-async-traits.md'; From = ': в заготовке этого импорта нет.'; To = '.' }
    @{ Page = 'm13-unsafe-c/03-unsafe-fns-traits.md'; From = 'Заготовки для реализаций типажа и `Drop` уже стоят в файле. В каждой'; To = 'В каждой' }
    @{ Page = 'm13-unsafe-c/03-unsafe-fns-traits.md'; From = 'Заполните заготовку `unsafe impl ByteView for Ratio`:'; To = 'Напишите `unsafe impl ByteView for Ratio`:' }
    @{ Page = 'm13-unsafe-c/07-safe-wrappers.md'; From = 'В файле есть заготовка `impl Clone for Buffer`.'; To = 'Напишите `impl Clone for Buffer`.' }
    @{ Page = 'm14-macros/03-proc-macros.md'; From = 'Замените заглушку в `answer`:'; To = 'Напишите макрос `answer`:' }
    @{ Page = 'm14-macros/05-attribute-macros.md'; From = '; в заготовке уже собраны `inputs` и `output`.'; To = '.' }
    @{ Page = 'm14-macros/05-attribute-macros.md'; From = 'список кортежей `(Ident, Token![=], LitInt)` уже разобран в заготовке.'; To = 'сначала разберите вход в список кортежей `(Ident, Token![=], LitInt)`.' }
    @{ Page = 'm14-macros/05-attribute-macros.md'; From = 'в заготовке уже переименована исходная функция и собран возвращаемый тип `returns`. Осталось собрать'; To = 'сначала переименуйте исходную функцию и соберите возвращаемый тип `returns`, затем соберите' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'Блок помечен `rust,ignore`: это файл `tests/lesson_06_ui.rs` крейта-потребителя.'; To = 'Блок помечен `rust,ignore`: это тест крейта-потребителя, на странице он не запускается.' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'граница `T: Ord` уже стоит в заготовке; тело'; To = 'граница `T: Ord`; тело' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'Задачи этого урока разложены по трём местам — как и тесты макроса.'; To = '' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'Задача 5 — настройка проверки сообщений об ошибках.'; To = '' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'тесты `check_struct_*` в `derive/src/tests.rs` проходят.'; To = 'тесты `check_struct_*` проходят.' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'Напишите вместо него обобщённую функцию `clamp(value, low, high)` в файле `src/lesson_06.rs`.'; To = 'Напишите вместо него обобщённую функцию `clamp(value, low, high)`.' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'В основном крейте лежат четыре случая в папке `tests/ui/` и запускающий их тест `tests/lesson_06_ui.rs`. Настройте проверку: запустите `cargo test --test lesson_06_ui`, перенесите файлы из папки `wip` в `tests/ui/` и запустите снова. Затем добавьте свой случай — например, вызов `matrix!` без точки с запятой.'; To = 'Сообщения об ошибках макроса проверяются ui-тестами (крейт `trybuild`): в папке `tests/ui/` лежат файлы случаев, тест прогоняет компиляцию каждого и сверяет сообщения с эталонными файлами `.stderr`. Настройте такую проверку для макроса `matrix!`: четыре случая с ошибками и эталоны к ним. Затем добавьте свой случай — например, вызов `matrix!` без точки с запятой.' }
    @{ Page = 'm14-macros/06-quality.md'; From = 'тест `lesson_06_error_messages` проходит; в каждом'; To = 'ui-тест проходит; в каждом' }
    # Урок 14.3 объясняет устройство на рабочем пространстве макросов: оно остаётся, но без имени папки курса.
    @{ Page = 'm14-macros/03-proc-macros.md'; From = 'Вот `Cargo.toml` крейта практикума:'; To = 'Вот `Cargo.toml` крейта процедурных макросов:' }
    @{ Page = 'm14-macros/03-proc-macros.md'; From = 'В практикуме этот урок устроен так:'; To = 'Рабочее пространство урока устроено так:' }
    @{ Page = 'm14-macros/03-proc-macros.md'; From = ('```text' + "`n" + 'm14-macros/practice/' + "`n"); To = ('```text' + "`n" + 'practice/' + "`n") }
)

function Apply-PublicRewrite($text, $page) {
    # Сначала точные правила страницы (они написаны по исходному тексту урока), затем общие.
    foreach ($rule in ($publicRewrite | Where-Object { -not $_.Rx })) {
        if ($rule.Page -ne $page) { continue }
        $count = ([regex]::Matches($text, [regex]::Escape($rule.From))).Count
        if ($count -ne 1) {
            Write-Host "Внимание: правило публичной версии для $page не применено — текст встречается $count раз: $($rule.From)"
            continue
        }
        $text = $text.Replace($rule.From, $rule.To)
    }
    foreach ($rule in ($publicRewrite | Where-Object { $_.Rx })) {
        $text = [regex]::Replace($text, $rule.From, $rule.To)
    }
    return $text
}

function Test-CourseFolder($sentence, $inPractice) {
    if ($sentence -match $courseFolder) { return $true }
    return ($inPractice -and $sentence -match $courseStub)
}

function Remove-CourseFolders($line, $inPractice) {
    # Адреса ссылок не считаются: имена папок в них читатель не видит.
    $plain = [regex]::Replace($line, '\]\([^)]*\)', ']')
    # Заголовок по предложениям не режется: с путями к файлам курса он уходит целиком
    # (опустевший раздел уберётся вместе с ним), а «Практикум» в заголовке — название урока.
    if ($line -match '^\s*#{1,6} ') {
        if ($plain -match $coursePath) { return '' }
        return $line
    }
    if (-not (Test-CourseFolder $plain $inPractice)) { return $line }
    if ($line -match '^\s*\|') { return '' }    # строка таблицы убирается целиком
    # Цитата теряет только предложения с отсылкой, маркер «>» остаётся.
    $prefix = ''
    $body = $line
    if ($line -match '^\s*>\s') {
        $prefix = $line.Substring(0, $line.IndexOf('>') + 1) + ' '
        $body = $line.Substring($prefix.Length)
    }
    $sentences = @([regex]::Split($body, '(?<=[.!?…])\s+(?=[А-ЯЁA-Z«"„(\[\d*`_])'))
    $keep = @($sentences | ForEach-Object {
        $sentence = [regex]::Replace($_, '\]\([^)]*\)', ']')
        if (-not (Test-CourseFolder $sentence $inPractice)) { return $true }
        foreach ($allowed in $keepCourseFolders) { if ($_.StartsWith($allowed)) { return $true } }
        return $false
    })
    # Первое предложение задаёт тему абзаца: без него остальное повисает («Каждая сломана…»),
    # поэтому такой абзац уходит целиком. Пункт списка без текста — тоже.
    if (-not $keep[0]) { return '' }
    $kept = @()
    for ($i = 0; $i -lt $sentences.Length; $i++) { if ($keep[$i]) { $kept += $sentences[$i] } }
    $result = ($kept -join ' ').Trim()
    if ($result -match '^(\d+\.|[-*+])$') { return '' }
    return $prefix + $result
}

function Remove-EmptySections($lines) {
    # Заголовок, после которого в публичной версии не осталось текста (всё ушло с отсылками
    # к папкам курса), убирается — вместе с ним может опустеть и раздел уровнем выше.
    $changed = $true
    while ($changed) {
        $changed = $false
        $fence = ''
        for ($i = 0; $i -lt $lines.Count; $i++) {
            $line = $lines[$i]
            if ($fence -eq '' -and $line -match '^\s*(`{3,}|~{3,})') { $fence = $Matches[1]; continue }
            if ($fence -ne '') {
                if ($line -match ('^\s*' + [regex]::Escape($fence.Substring(0, 1)) + '{' + $fence.Length + ',}\s*$')) { $fence = '' }
                continue
            }
            if ($line -notmatch '^(#{1,6}) ') { continue }
            $level = $Matches[1].Length
            $j = $i + 1
            while ($j -lt $lines.Count -and $lines[$j].Trim() -eq '') { $j++ }
            if ($j -ge $lines.Count) { $empty = $true }
            elseif ($lines[$j] -match '^(#{1,6}) ') { $empty = $Matches[1].Length -le $level }
            else { $empty = $false }
            if ($empty) {
                $lines.RemoveAt($i)
                if ($i -lt $lines.Count -and $lines[$i].Trim() -eq '') { $lines.RemoveAt($i) }
                $changed = $true
                break
            }
        }
    }
    return ($lines -join "`n")
}

function Convert-Page($text, $pageDir) {
    # Внутри блоков кода (между ``` … ```) текст не меняется.
    $out = New-Object System.Collections.Generic.List[string]
    $fence = ''      # открывающий маркер текущего блока кода, например ```
    $skipBlock = $false   # блок кода вводился убранным абзацем — весь пропускается
    $afterBlank = $true
    $inQuiz = $false        # раздел «## Тест» — вопросы урока
    $inAnswers = $false     # блок «Ответы на тест» в конце урока
    $inPractice = $false    # раздел «## Практика» — там считают и заготовки задач
    # Публичная версия: нумерованный список, потерявший пункты, перенумеровывается.
    # Ключ — отступ списка, значение: список ещё продолжается / номер следующего пункта.
    $listOpen = @{}
    $listNext = @{}
    foreach ($line in ($text -split "`n")) {
        if ($fence -ne '') {
            # Внутри блока кода текст не меняется; блок, введённый убранным абзацем, пропускается.
            $closes = $line -match ('^\s*' + [regex]::Escape($fence.Substring(0, 1)) + '{' + $fence.Length + ',}\s*$')
            if ($closes) { $fence = '' }
            if ($skipBlock) {
                if ($closes) { $skipBlock = $false; $afterBlank = $true }
                continue
            }
            $out.Add($line)
            $afterBlank = $false
            continue
        }
        if ($skipBlock -and $line.Trim() -eq '') { continue }
        if ($line -match '^(\s*)(`{3,}|~{3,})(.*)$') {
            $indent = $Matches[1]
            $fence = $Matches[2]
            $info = $Matches[3].Trim()
            # Запускаемые примеры на Rust можно править прямо на странице.
            if ($info -match '^rust$|^rust,' -and $info -notmatch 'ignore|no_run|noplayground|editable') {
                $line = $indent + $fence + $info + ',editable'
            }
            if ($skipBlock) { continue }
            $out.Add($line)
            $afterBlank = $false
            continue
        }
        $skipBlock = $false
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
                # Ссылка на служебную страницу (она есть только в локальной версии) становится текстом.
                if ($Public -and $target -match '(^|/)(PROGRESS|AUTHORING)\.md$') { return $label }
                if ($target -match '\.md$') { return "*$label* (готовится)" }
                return '`' + $label + '`'
            }
            $expected = $sitePathOf[$full]
            if ($pageDir -ne $root) { $expected = '../' + $expected }
            if ($target -eq $expected) { return $m.Value }
            return '[' + $m.Groups['text'].Value + '](' + $expected + $m.Groups['anchor'].Value + ')'
        })
        # Публичная версия: следим за нумерованными списками, чтобы перенумеровать уцелевшие пункты.
        # Отступ считается вместе с маркерами цитат: пункты цитаты не смешиваются с текстом вокруг.
        $lead = ''
        $rest = $line
        $depth = 0
        $number = 0
        if ($Public) {
            $lead = [regex]::Match($line, '^[ >]*').Value
            $depth = ($lead -replace '>', '').Length
            $rest = $line.Substring($lead.Length)
            if ($rest -match '^(\d+)\.\s') { $number = [int]$Matches[1] }
            if ($line.Trim() -ne '') {
                # Непустая строка левее списка или того же отступа без номера завершает его.
                foreach ($open in @($listOpen.Keys)) {
                    if ($listOpen[$open] -and ($depth -lt $open -or ($depth -eq $open -and $number -eq 0))) {
                        $listOpen[$open] = $false
                    }
                }
            }
            if ($number -gt 0 -and -not $listOpen[$depth]) {
                $listOpen[$depth] = $true
                $listNext[$depth] = $number
            }
        }
        # Вопросы теста и ответы к ним не трогаем: там файл курса — лишь пример в формулировке.
        if ($line -match '^## ') {
            $inQuiz = $line -match '^## Тест\b'
            $inPractice = $line -match '^## Практика\b'
        }
        if ($line -match '<summary>Ответы на тест</summary>') { $inAnswers = $true }
        if ($line -match '</details>') { $inAnswers = $false }
        if ($Public -and -not $inQuiz -and -not $inAnswers) {
            $kept = Remove-CourseFolders $line $inPractice
            # Цветной блок, из которого ушёл весь текст, тоже убирается.
            if ($kept -eq '' -and $out.Count -gt 0 -and $out[$out.Count - 1] -match '^> \[!\w+\]$') {
                $out.RemoveAt($out.Count - 1)
            }
            # Абзац с двоеточием в конце вводил блок кода — дерево папок практики или команду
            # с решениями: без него блок ни о чём, и блок уходит вместе с абзацем.
            if ($kept -eq '' -and $line.TrimEnd() -match '[:：]$') { $skipBlock = $true }
            $line = $kept
        }
        if ($Public -and $number -gt 0) {
            if ($line.Trim() -eq '') { $line = '' }    # пункт ушёл целиком — номер не расходуется
            else {
                if ($listNext[$depth] -ne $number) {
                    $line = $lead + $listNext[$depth] + $rest.Substring($number.ToString().Length)
                }
                $listNext[$depth]++
            }
        }
        $out.Add($line)
        $afterBlank = ($line -eq '')
    }
    if ($Public) { return (Remove-EmptySections $out) }
    return ($out -join "`n")
}


# --- 4a. Практика: что проверяется в браузере и чьи решения проверены ----------------

# site\practice-check.txt составляет tools\practice-check.py. Для каждого урока и экзамена
# там сказано, собирается ли «заготовка + тесты» одной программой (ею сайт отвечает на Rust
# Playground) и проходят ли тесты эталонного решения в крейте практики. Кнопка «Проверить»
# ставится только при первой проверке, решение показывается только при второй. Строка
# «module» говорит, собирается ли крейт модуля с одними заготовками: тогда его архив задач
# выдаётся читателю.
$practiceOf = @{}      # «m01-basics/lesson_01» → @{ Browser; Solution; Stub; Hashes }
$kitOf = @{}           # папка модуля → @{ Build; Hash }
$blockersOf = @{}      # папка модуля → уроки, чья заготовка не компилируется до решения задачи
$blockersByDesign = @{}  # папка модуля → решения таких уроков проходят тесты, то есть это замысел, а не ошибка
$hasCheck = @{}         # папка модуля → хотя бы один урок проверяется кнопкой «Проверить»
$needsLocalTasks = @{}  # папка модуля → есть задачи с файлами, которые не проверить кнопкой
$manifestPath = Join-Path $site 'practice-check.txt'
if (Test-Path $manifestPath) {
    foreach ($line in [System.IO.File]::ReadAllLines($manifestPath)) {
        $f = $line -split "`t"
        if ($f.Count -lt 4) { continue }
        if ($f[0] -eq 'module') { $kitOf[$f[1]] = @{ Build = $f[2]; Hash = $f[3]; Note = $f[4] } }
        else {
            $practiceOf[$f[0]] = @{ Browser = $f[1]; Solution = $f[2]; Hashes = @($f[4], $f[5], $f[6]) }
            if ($f.Count -ge 14 -and ($f[8] -ne '' -or $f[11] -ne '')) {
                # Другие файлы урока: заготовка и (или) решение лежат вне стандартных файлов —
                # путь от папки practice, признак элементов «/// Задача N …» и суммы файлов.
                $practiceOf[$f[0]].Extra = @{ Stub = $f[8]; StubMarker = $f[9]; Sol = $f[11]; SolMarker = $f[12]; Hashes = @($f[10], $f[13]) }
            }
            if ($f[3] -eq 'error') {
                $module = $f[0].Split('/')[0]
                if (-not $blockersOf.ContainsKey($module)) {
                    $blockersOf[$module] = New-Object System.Collections.Generic.List[string]
                    $blockersByDesign[$module] = $true
                }
                $blockersOf[$module].Add($f[0])
                if ($f[2] -ne 'pass') { $blockersByDesign[$module] = $false }
            }
            if ($f[1] -eq 'check') { $hasCheck[$f[0].Split('/')[0]] = $true }
            # В модуле есть задачи с файлами, которые не проверить кнопкой: им нужно
            # пояснение, как работать дома, если архиву модуля не выпущен.
            if ($f[3] -ne 'none' -and $f[1] -ne 'check') { $needsLocalTasks[$f[0].Split('/')[0]] = $true }
        }
    }
}

# Номер материала «m09-advanced-traits/lesson_03» → «9.3»; экзамен → «практических задач экзамена».
function Get-MaterialLabel($key) {
    if ($key -match '/exam$') { return 'практических задач экзамена' }
    # Скобки вокруг приведения обязательны: без них к Int32 приводится вся сумма.
    if ($key -match '^m(\d+)-[^/]+/lesson_(\d+)$') { return ([int]$Matches[1]).ToString() + '.' + ([int]$Matches[2]).ToString() }
    return $key
}

# Блок для модуля без архива задач. Если заготовки отдельных уроков не компилируются, пока
# их задачи не решены (и эталонные решения при этом проходят), так и говорится; иначе —
# честное «архив не собирается». Публикуется вместо ссылки на архив.
function New-NoKitNote($dir) {
    # Строки собираются по одной: оператор -f внутри списка элементов массива
    # применяется ко всему массиву, и блок склеивается в одну строку.
    if (-not $blockersOf.ContainsKey($dir) -or -not $blockersByDesign[$dir]) {
        $plain = '> **Архив задач этого модуля не собирается.** {0}' -f (Get-NoKitHow $dir)
        return @('', '> [!NOTE]', $plain)
    }
    $names = @($blockersOf[$dir] | ForEach-Object { Get-MaterialLabel $_ })
    $list = $names -join ', '
    if ($names.Count -gt 1) {
        $cut = $list.LastIndexOf(', ')
        $list = $list.Substring(0, $cut) + ' и' + $list.Substring($cut + 1)
    }
    $note = ('> **Задачи этого модуля — на страницах уроков.** Заготовки уроков {0} не компилируются, пока эти задачи не решены, ' +
        'поэтому весь крейт модуля собирается только после них. {1}') -f $list, (Get-NoKitHow $dir)
    return @('', '> [!NOTE]', $note)
}

# Как читатель проверяет задачи модуля без архива: кнопкой на странице или в своём крейте.
function Get-NoKitHow($dir) {
    if ($hasCheck.ContainsKey($dir) -and $hasCheck[$dir]) {
        return 'Задачи, у которых есть кнопка «Проверить», проверяйте ею на странице урока.'
    }
    return 'Заготовка и тесты — на странице урока: перенесите их в свой крейт.'
}

# Где лежат задачи скачанного архива: папка practice модуля или папка нужного урока
# (модуль с раскладкой по урокам — «split» в таблице практики).
function Get-KitWhere($dir, $kind) {
    if ($kitOf[$dir].Build -eq 'split') {
        # Раскладка по урокам: папка экзамена называется так же, как страница экзамена.
        if ($kind -eq 'exam') { return 'папку `exam`' }
        return 'папку нужного урока'
    }
    return 'папку `practice`'
}

# Уроки раскладки по урокам, чья папка не собирается, пока не написаны их заготовки.
function Get-KitCaveat($dir) {
    $note = $kitOf[$dir].Note
    if ($kitOf[$dir].Build -ne 'split' -or $note -notmatch 'не собираются до решения: (.+)$') { return '' }
    $caveat = ' Не собираются, пока задачи не решены: папки {0}.' -f $Matches[1]
    return $caveat
}

# Элементы другого файла урока (крейта процедурных макросов), помеченные «/// Задача N <признак>»:
# номер задачи → код, а отдельно — общие строки до первого маркера (импорты).
function Get-MarkedParts($path, $marker) {
    $parts = @{}
    $header = New-Object System.Collections.Generic.List[string]
    $current = 0
    $seen = $false
    foreach ($line in ((Get-SiteCode $path).TrimEnd("`n") -split "`n")) {
        if ($line -match '^/// Задача (\d+)') {
            $seen = $true
            $current = 0
            if ($line.Contains($marker)) {
                $current = [int]$Matches[1]
                $parts[$current] = New-Object System.Collections.Generic.List[string]
            }
        }
        if ($current -gt 0) { $parts[$current].Add($line) }
        elseif (-not $seen -and $line.Trim() -ne '') { $header.Add($line) }
    }
    foreach ($n in @($parts.Keys)) {
        while ($parts[$n].Count -gt 0 -and $parts[$n][$parts[$n].Count - 1].Trim() -eq '') { $parts[$n].RemoveAt($parts[$n].Count - 1) }
    }
    return @{ Header = ($header -join "`n"); Parts = $parts }
}

function Get-StringHash($text) {
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        return ([System.BitConverter]::ToString($sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text))).Replace('-', '').ToLower()).Substring(0, 16)
    }
    finally { $sha.Dispose() }
}

# Контрольная сумма текста файла без перевода строк CRLF — как в функции text_hash
# инструмента practice-check.py: так сумма не зависит от настроек Git.
function Get-TextHash($path) {
    if (-not (Test-Path -LiteralPath $path)) { return '-' }
    return (Get-StringHash ([System.Text.Encoding]::UTF8.GetString([System.IO.File]::ReadAllBytes($path)).Replace("`r`n", "`n")))
}

# Файлы архива задач модуля: папка practice без решений и служебных папок (target — сборка,
# wip — сообщения компилятора, которые оставляет trybuild после запуска тестов урока).
function Get-KitFiles($module) {
    return @(Get-ChildItem (Join-Path $module 'practice') -Recurse -File | Where-Object {
        $_.FullName -notmatch '\\target\\|\\wip\\|\\src\\solutions\\|\\src\\solutions\.rs$|\\\.git\\'
    })
}

# Сумма всех файлов архива — как в функции kit_digest инструмента: суммы отдельных
# файлов сортируются как строки, поэтому порядок не зависит от локали.
function Get-KitHash($module) {
    $parts = @((Get-KitFiles $module) | ForEach-Object {
        Get-StringHash ($_.FullName.Substring($module.Length + 1).Replace('\', '/') + [char]0 +
            [System.Text.Encoding]::UTF8.GetString([System.IO.File]::ReadAllBytes($_.FullName)).Replace("`r`n", "`n"))
    })
    [Array]::Sort($parts, [System.StringComparer]::Ordinal)
    return (Get-StringHash ($parts -join "`n"))
}

# Строка манифеста действует, пока файлы задач не изменились: суммы сверяются при каждой сборке.
function Get-Practice($key, $paths) {
    if (-not $practiceOf.ContainsKey($key)) { return $null }
    $row = $practiceOf[$key]
    for ($i = 0; $i -lt 3; $i++) {
        if ((Get-TextHash $paths[$i]) -ne $row.Hashes[$i]) {
            Write-Host "Задачи изменены после проверки: $key — запустите python tools\practice-check.py"
            return $null
        }
    }
    return $row
}

# Архив задач модуля выдаётся, когда крейт с заготовками собирается и не изменился с проверки.
$kitReady = @{}   # папка модуля → результат проверки (сумма считается один раз)
function Test-KitReady($book) {
    if ($kitReady.ContainsKey($book.Dir)) { return $kitReady[$book.Dir] }
    $ready = $false
    if ($kitOf.ContainsKey($book.Dir)) {
        $module = Join-Path $root $book.Dir
        if ((Test-Path (Join-Path $module 'practice\Cargo.toml')) -and (Get-KitHash $module) -eq $kitOf[$book.Dir].Hash) {
            $ready = ($kitOf[$book.Dir].Build -eq 'ok' -or $kitOf[$book.Dir].Build -eq 'split')
        }
        else {
            Write-Host "Задачи модуля изменены после проверки: $($book.Dir) — запустите python tools\practice-check.py"
        }
    }
    $kitReady[$book.Dir] = $ready
    return $ready
}

# Код файла практики для показа на сайте: без шапки `//!` (в ней сказано, как запускать
# тесты из папки курса) и без хвоста с подключением файлов тестов — таких подключений
# может быть несколько подряд (тесты и тесты со звёздочкой). Та же подготовка —
# в функциях strip_header и strip_tail инструмента practice-check.py.
function Get-SiteCode($path) {
    $lines = @([System.IO.File]::ReadAllText($path) -replace "`r`n", "`n" | ForEach-Object { $_.TrimEnd("`n") -split "`n" })
    while ($lines.Count -gt 0) {
        $i = $lines.Count - 1
        while ($i -ge 0 -and $lines[$i].Trim() -eq '') { $i-- }
        if ($i -lt 0 -or $lines[$i] -notmatch '^\s*(pub(\([a-z]+\))? )?mod \w+;\s*$') { break }
        $i--
        if ($i -lt 0 -or $lines[$i] -notmatch '^\s*#\[path\s*=\s*"[^"]*\.rs"\]\s*;?\s*$') { break }
        $i--
        while ($i -ge 0 -and $lines[$i] -match '^\s*#\[cfg\(.*\)\]\s*$') { $i-- }
        if ($i -lt 0) { $lines = @() } else { $lines = @($lines[0..$i]) }
    }
    $j = 0
    while ($j -lt $lines.Count -and $lines[$j].StartsWith('//!')) { $j++ }
    if ($j -ge $lines.Count) { return '' }
    return ((@($lines[$j..($lines.Count - 1)]) -join "`n").Trim() + "`n")
}

# Эталонные решения, разбитые по задачам: номер задачи → код от комментария «/// Задача N»
# (встречается и «// Задача N») до следующего такого комментария.
function Get-SolutionParts($path) {
    $parts = @{}
    $current = 0
    foreach ($line in ((Get-SiteCode $path).TrimEnd("`n") -split "`n")) {
        if ($line -match '^//[/!]? Задача (\d+)\b') {
            $current = [int]$Matches[1]
            $parts[$current] = New-Object System.Collections.Generic.List[string]
        }
        if ($current -gt 0) { $parts[$current].Add($line) }
    }
    foreach ($n in @($parts.Keys)) {
        while ($parts[$n].Count -gt 0 -and $parts[$n][$parts[$n].Count - 1].Trim() -eq '') { $parts[$n].RemoveAt($parts[$n].Count - 1) }
    }
    return $parts
}

# Статичный блок кода: без кнопки запуска mdBook — решения и заготовки без кнопки
# «Проверить» зависят от крейтов, которых нет на Rust Playground.
function Add-CodeBlock($list, $code) {
    $list.Add('```rust,ignore')
    foreach ($line in ($code.TrimEnd("`n") -split "`n")) { $list.Add($line) }
    $list.Add('```')
}

# Решение одной задачи — под спойлером.
function New-SolutionBlock($title, $code) {
    $block = New-Object System.Collections.Generic.List[string]
    $block.Add('')
    $block.Add('<details class="rc-solution">')
    $block.Add("<summary>$title</summary>")
    $block.Add('')
    Add-CodeBlock $block $code
    $block.Add('')
    $block.Add('</details>')
    # Пустая строка после блока: иначе следующий заголовок задачи становится частью HTML-блока.
    $block.Add('')
    return $block
}

# В раздел «Практика» урока (у экзамена — «Практические задачи») добавляются заготовка,
# с которой начинается решение, и решения под спойлером; в публичной версии — ещё ссылка
# на архив задач модуля. Обрабатывается уже преобразованный текст страницы.
function Add-Practice($text, $page, $book) {
    if ($page.Kind -ne 'lesson' -and $page.Kind -ne 'exam') { return $text }

    if ($page.Kind -eq 'lesson' -and $page.Text -match '(?m)^## Практика\b') {
        # Оценка времени урока — по объёму текста, задач и вопросов теста.
        $words = [regex]::Matches($page.Text, '\S+').Count
        $tasks = [regex]::Matches($page.Text, '(?m)^### Задача \d+').Count
        # Вопросы считаются только в разделе «Тест»: в ответах те же номера.
        $quiz = [regex]::Match($page.Text, '(?ms)^## Тест\b.*?(?=<details>|^## |\z)').Value
        $questions = [regex]::Matches($quiz, '(?m)^\*\*\d+\.\*\* ').Count
        $minutes = [math]::Ceiling(($words / 170 + $tasks * 6 + $questions * 1.5) / 5) * 5
        $text = [regex]::Replace($text, '(?m)^(\*\*Модуль:\*\* .*· \*\*Урок \d+ из \d+\*\*)(  )$',
            ('${1} · **Время:** ≈ ' + $minutes + ' минут${2}'), 1)
    }

    $name = 'exam'
    if ($page.Kind -eq 'lesson') { $name = 'lesson_' + $page.File.BaseName.Substring(0, 2) }
    $module = Join-Path $root $book.Dir
    $paths = @((Join-Path $module "practice\src\$name.rs"), (Join-Path $module "practice\src\${name}_tests.rs"),
        (Join-Path $module "practice\src\solutions\$name.rs"))
    $row = Get-Practice "$($book.Dir)/$name" $paths
    if ($null -eq $row) { return $text }
    # Задачи урока могут лежать не в файле урока (дипломный модуль): тогда на странице
    # остаётся только ссылка на архив модуля.
    $noStub = -not (Test-Path $paths[0])
    if ($noStub -and -not (Test-Path (Join-Path $src "downloads\$($book.Dir)-practice.zip"))) { return $text }

    $checkable = (-not $noStub -and $row.Browser -eq 'check')
    $solved = (-not $noStub -and $row.Solution -eq 'pass')
    # Код заготовки без служебных строк; у урока с работой в другом крейте он пуст.
    $stubCode = ''
    if (-not $noStub) { $stubCode = (Get-SiteCode $paths[0]).Trim() }
    # Заготовка и (или) решение урока лежат в другом файле практики (крейте процедурных
    # макросов): таблица называет файл и признак элементов этого урока.
    $extraStub = ''
    $extraStubNumbers = @()
    $extraParts = @{}
    if ($row.ContainsKey('Extra')) {
        $extra = $row.Extra
        $i = 0
        foreach ($rel in @($extra.Stub, $extra.Sol)) {
            if ($rel -ne '' -and (Get-TextHash (Join-Path $module "practice\$rel")) -ne $extra.Hashes[$i]) {
                Write-Host "Задачи изменены после проверки: $($book.Dir)/$name ($rel) — запустите python tools\practice-check.py"
            }
            $i++
        }
        if ($extra.Stub -ne '') {
            $marked = Get-MarkedParts (Join-Path $module "practice\$($extra.Stub)") $extra.StubMarker
            $extraStubNumbers = @($marked.Parts.Keys | Sort-Object)
            $lines = New-Object System.Collections.Generic.List[string]
            if ($marked.Header -ne '') { $lines.Add($marked.Header); $lines.Add('') }
            foreach ($n in $extraStubNumbers) {
                foreach ($l in $marked.Parts[$n]) { $lines.Add($l) }
                $lines.Add('')
            }
            $extraStub = ($lines -join "`n").Trim()
        }
        if ($solved -and $extra.Sol -ne '') {
            $extraParts = (Get-MarkedParts (Join-Path $module "practice\$($extra.Sol)") $extra.SolMarker).Parts
        }
        # Стандартной заготовки нет — код другого файла и есть заготовка урока.
        if ($stubCode -eq '' -and $extraStub -ne '') { $stubCode = $extraStub; $extraStub = '' }
    }
    $starter = New-Object System.Collections.Generic.List[string]
    $starter.Add('')
    if ($checkable) {
        # Код без `todo!()` — задачи «почини программу по сообщению компилятора» (урок 0.4).
        if ($stubCode -match 'todo!\(') {
            $intro = '**Заготовка задач.** Вписывайте решение вместо `todo!()` прямо в этом блоке и нажимайте «Проверить» над кодом (или `Ctrl`+`Enter`): тесты урока выполнятся на сервере Rust Playground.'
        }
        else {
            $intro = '**Заготовка задач.** Код пока не компилируется — это задумано. Нажимайте «Проверить» над кодом (или `Ctrl`+`Enter`), читайте сообщение компилятора и исправляйте: тесты урока выполнятся на сервере Rust Playground.'
        }
        $starter.Add($intro)
    }
    elseif ($stubCode -ne '') {
        $starter.Add('**Заготовка задач.** Код, с которого начинается решение.')
    }
    $starter.Add('')
    if ($checkable) {
        # Тесты лежат рядом с блоком в скрытом элементе — их добавляет к коду site\course.js.
        $starter.Add('<script type="text/plain" class="rc-tests">')
        foreach ($line in ([System.IO.File]::ReadAllText($paths[1]) -replace "`r`n", "`n" -split "`n")) { $starter.Add($line) }
        $starter.Add('</script>')
        $starter.Add('')
        $starter.Add('```rust,editable,check')
        foreach ($line in ((Get-SiteCode $paths[0]).TrimEnd("`n") -split "`n")) { $starter.Add($line) }
        $starter.Add('```')
    }
    elseif ($stubCode -ne '') {
        Add-CodeBlock $starter $stubCode
    }
    # Нет ни кнопки, ни архива модуля — тесты показывают свёрнутым блоком: читатель унесёт их в свой крейт.
    if (-not $checkable -and -not (Test-Path (Join-Path $src "downloads\$($book.Dir)-practice.zip")) -and (Test-Path $paths[1])) {
        $starter.Add('')
        $starter.Add('<details class="rc-lesson-tests">')
        $starter.Add('<summary>Тесты к задачам</summary>')
        $starter.Add('')
        Add-CodeBlock $starter (Get-SiteCode $paths[1])
        $starter.Add('')
        $starter.Add('</details>')
        $starter.Add('')
    }
    # Вторая заготовка — задачи того же урока в другом крейте (например, функциях крейта
    # процедурных макросов): статичным блоком рядом с проверяемой.
    if ($extraStub -ne '') {
        $second = '**Заготовка задач {0}.** Код, с которого начинается решение.' -f ($extraStubNumbers -join ', ')
        $starter.Add($second)
        $starter.Add('')
        Add-CodeBlock $starter $extraStub
    }

    # Ссылка на архив, пояснение вместо неё и свёрнутые тесты — в обеих версиях сайта:
    # локальная сборка показывает то же, что увидит читатель (архивы собираются всегда).
    $callout = New-Object System.Collections.Generic.List[string]
    if (Test-Path (Join-Path $src "downloads\$($book.Dir)-practice.zip")) {
        $link = '[архив задач модуля](../downloads/' + $book.Dir + '-practice.zip)'
        if (Test-Path (Join-Path $src 'downloads\rust-course-practice.zip')) { $link += ' или [всего курса](../downloads/rust-course-practice.zip)' }
        $callout.Add('')
        $callout.Add('> [!TIP]')
        # Форматная строка собирается отдельно: внутри списка аргументов метода запятая
        # разделяла бы аргументы Add, а не оператора -f.
        $tip = ('> **Задачи на своём компьютере.** Скачайте {0}, распакуйте и откройте {1}: ' +
            'команда `cargo test {2}` проверит эти задачи.' + (Get-KitCaveat $book.Dir)) -f $link, (Get-KitWhere $book.Dir $page.Kind), $name
        $callout.Add($tip)
    }
    elseif (-not $checkable) {
        # Урок без кнопки в модуле без архива: читателю нужен способ проверить задачи дома.
        # Проверяемому кнопкой уроку архив не нужен — блока нет.
        $callout.AddRange([string[]](New-NoKitNote $book.Dir))
    }

    $parts = @{}
    if ($solved) { $parts = Get-SolutionParts $paths[2] }
    foreach ($n in @($extraParts.Keys)) { if (-not $parts.ContainsKey($n)) { $parts[$n] = $extraParts[$n] } }
    $solution = ''
    if ($solved) { $solution = (Get-SiteCode $paths[2]).Trim() }
    # Общего спойлера хватает не всем задачам — решения из другого файла урока уходят туда же.
    if ($solved -and $extraParts.Count -gt 0) {
        foreach ($n in @($extraParts.Keys | Sort-Object)) {
            $solution = ($solution + "`n`n" + ($extraParts[$n] -join "`n")).Trim()
        }
    }

    $out = New-Object System.Collections.Generic.List[string]
    $inSection = $false     # внутри раздела практики
    $task = @{ Number = 0 } # номер задачи, чей раздел ещё открыт
    $starterDone = $false
    $calloutDone = ($callout.Count -eq 0)
    $fence = ''

    # Решение задачи встаёт перед следующим заголовком; когда разбиение по задачам
    # неполное, всё решение уходит в конец раздела. Номер задачи лежит в таблице:
    # блок сценария меняет сам объект, а не переменную вокруг него.
    $closeTask = {
        if ($task.Number -gt 0 -and $perTask -and $parts.ContainsKey($task.Number)) {
            $out.AddRange([string[]](New-SolutionBlock "Решение задачи $($task.Number)" ($parts[$task.Number] -join "`n")))
        }
        $task.Number = 0
    }

    # Сначала — список задач раздела: по нему видно, всем ли задачам хватает своей части решения.
    $sectionPattern = '(?ms)^## Практика\b.*?(?=^## |\z)'
    $taskPattern = '(?m)^### Задача (\d+)\b'
    if ($page.Kind -eq 'exam') {
        $sectionPattern = '(?ms)^## Практические задачи\b.*?(?=^## |\z)'
        $taskPattern = '(?m)^\*\*Задача (\d+)\b'
    }
    $match = [regex]::Match($text, $sectionPattern)
    if (-not $match.Success) { return $text }
    $taskNumbers = @([regex]::Matches($match.Value, $taskPattern) | ForEach-Object { [int]$_.Groups[1].Value })
    $perTask = ($solved -and $taskNumbers.Count -gt 0)
    foreach ($n in $taskNumbers) { if (-not $parts.ContainsKey($n)) { $perTask = $false } }

    foreach ($line in ($text -split "`n")) {
        if ($fence -ne '') {
            if ($line -match ('^\s*' + [regex]::Escape($fence.Substring(0, 1)) + '{' + $fence.Length + ',}\s*$')) { $fence = '' }
            $out.Add($line)
            continue
        }
        if ($line -match '^\s*(`{3,}|~{3,})') { $fence = $Matches[1]; $out.Add($line); continue }
        if ($line -match '^## ') {
            if ($inSection) {
                & $closeTask
                if ($solved -and -not $perTask) { $out.AddRange([string[]](New-SolutionBlock 'Решение задач' $solution)) }
            }
            $inSection = (($page.Kind -eq 'lesson' -and $line -match '^## Практика\b') -or ($page.Kind -eq 'exam' -and $line -match '^## Практические задачи\b'))
            $out.Add($line)
            continue
        }
        if ($inSection) {
            if (-not $calloutDone) { $calloutDone = $true; $out.AddRange($callout) }
            if ($line -match $taskPattern) {
                if (-not $starterDone) { $starterDone = $true; if (-not $noStub) { $out.AddRange($starter) } }
                $number = [int]$Matches[1]
                & $closeTask
                $task.Number = $number
            }
            elseif ($line -match '^#{3,6} ') { & $closeTask }
        }
        $out.Add($line)
    }
    if ($inSection) {
        & $closeTask
        if ($solved -and -not $perTask) { $out.AddRange([string[]](New-SolutionBlock 'Решение задач' $solution)) }
    }
    $result = $out -join "`n"
    if ($page.Kind -eq 'exam' -and $solved) {
        # Решения задач экзамена скрыты, пока не проверены ответы (открывает site\course.js).
        $result = $result.Replace('<details class="rc-solution">', '<details class="rc-solution" hidden>')
        $result = $result.Replace('Ключ с пояснениями откроется на этой странице',
            'Ключ с пояснениями и решения практических задач откроются на этой странице')
    }
    return $result
}

# Ответы на тест остаются на месте, но скрыты до прохождения теста (site\course.js).
# В уроках `<details>` и `<summary>` стоят как на одной строке, так и на разных.
function Add-QuizLock($text) {
    $locked = [regex]::Replace($text, '(?m)^<details>(\s*<summary>Ответы на тест</summary>)', '<details class="rc-answers" hidden>$1')
    if ($locked -notmatch '<details class="rc-answers" hidden>') {
        Write-Host "Внимание: блок «Ответы на тест» не найден — ответы останутся открытыми."
    }
    return $locked
}

# Ответы к экзамену встают на страницу экзамена — тем же блоком, что открывается после теста.
# Заголовок и шапка страницы ответов пропускаются, заголовки разделов становятся строками:
# в оглавлении страницы ответов быть не должно.
function New-AnswersBlock($text) {
    $lines = $text -split "`n"
    $out = New-Object System.Collections.Generic.List[string]
    $out.Add('<div class="rc-answers" hidden>')
    $out.Add('')
    $i = 0
    while ($i -lt $lines.Count -and -not $lines[$i].StartsWith('# ')) { $i++ }
    $i++
    while ($i -lt $lines.Count -and $lines[$i].Trim() -eq '') { $i++ }
    while ($i -lt $lines.Count -and $lines[$i].Trim() -ne '') { $i++ }
    for (; $i -lt $lines.Count; $i++) {
        $line = $lines[$i]
        if ($line -match '^#{2,6} (.+)$') { $out.Add(''); $out.Add('**' + $Matches[1] + '**'); $out.Add(''); continue }
        $out.Add($line)
    }
    while ($out.Count -gt 2 -and $out[$out.Count - 1].Trim() -eq '') { $out.RemoveAt($out.Count - 1) }
    $out.Add('')
    $out.Add('</div>')
    return ($out -join "`n")
}

# --- 4b. Архивы задач ------------------------------------------------------------

# Папка practice каждого модуля без решений (src/solutions) и без служебных папок —
# в архив: mNN-slug/mNN-slug/practice/…, чтобы пути из уроков оставались верными.
# Отдаются только модули с проверенными решениями. Элемент архива — либо файл (Path),
# либо готовый текст (Text): так внутрь попадает переписанный lib.rs раскладки по урокам.
function Add-ZipEntry($zip, $item) {
    if ($item.ContainsKey('Path')) {
        [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $item.Path, $item.Entry, 'Optimal')
        return
    }
    $entry = $zip.CreateEntry($item.Entry)
    $writer = New-Object System.IO.StreamWriter($entry.Open(), (New-Object System.Text.UTF8Encoding($false)))
    try { $writer.Write($item.Text) } finally { $writer.Dispose() }
}

function Get-KitItems($module) {
    $items = New-Object System.Collections.Generic.List[object]
    foreach ($file in (Get-KitFiles $module)) {
        $items.Add(@{ Path = $file.FullName; Entry = $file.FullName.Substring($root.Length + 1).Replace('\', '/') })
    }
    return $items
}

# Раскладка по урокам («split» в таблице практики): весь крейт с заготовками не собирается,
# потому что заготовки одних уроков мешают другим. Каждому уроку — своя папка с крейтом,
# где объявлен только он; общее для всех (манифест, крейт процедурных макросов) повторяется.
# Так же раскладывает копию функция split_copy инструмента practice-check.py.
function Get-SplitKit($module, $book) {
    $items = New-Object System.Collections.Generic.List[object]
    $base = Join-Path $module 'practice'
    $moduleLine = '^\s*(pub(\([a-z]+\))? )?mod (exam|lesson_\d\d);\s*$'
    # Уроки без файлов задач (нет заготовки и тестов) в раскладку не входят.
    $names = @($practiceOf.Keys | Where-Object { $_.StartsWith("$($book.Dir)/") -and $practiceOf[$_].Solution -ne 'none' } | ForEach-Object { $_.Split('/')[1] } | Sort-Object)
    foreach ($name in $names) {
        foreach ($file in (Get-KitFiles $module)) {
            $rel = $file.FullName.Substring($base.Length + 1).Replace('\', '/')
            $parts = $rel.Split('/')
            $stem = [System.IO.Path]::GetFileNameWithoutExtension($rel)
            # Общее для всех уроков: манифест, крейт процедурных макросов и папки benches,
            # examples и src/bin (их цели объявлены в манифесте). Так же раскладывает копию
            # функция split_copy инструмента practice-check.py.
            $shared = $parts[0] -eq 'Cargo.toml' -or $parts[0] -eq 'Cargo.lock' -or $parts[0] -eq 'derive' -or $parts[0] -eq 'benches' -or $parts[0] -eq 'examples' -or ($parts[0] -eq 'src' -and $parts[1] -eq 'bin')
            $own = ($parts[0] -eq 'src' -and $parts[-1] -eq 'lib.rs') -or $stem.StartsWith($name) -or ($parts[0] -eq 'tests' -and $parts.Count -gt 2)
            if (-not ($shared -or $own)) { continue }
            $entry = "$($book.Dir)/$name/$rel"
            if ($parts[0] -eq 'src' -and $parts[-1] -eq 'lib.rs') {
                # Объявления остальных уроков убираются вместе с атрибутами `#[...]` над ними:
                # оставленный атрибут прилип бы к следующему объявлению. Так же делает
                # функция keep_modules инструмента practice-check.py.
                $kept = New-Object System.Collections.Generic.List[string]
                $pending = New-Object System.Collections.Generic.List[string]
                foreach ($line in [System.IO.File]::ReadAllLines($file.FullName)) {
                    if ($line.Trim() -match '^#\[[^\]]*\]$') { $pending.Add($line); continue }
                    if ($line -match $moduleLine) {
                        if ($line.Trim() -eq "pub mod $name;") { $kept.AddRange($pending); $kept.Add($line) }
                        $pending.Clear()
                        continue
                    }
                    $kept.AddRange($pending)
                    $pending.Clear()
                    $kept.Add($line)
                }
                $items.Add(@{ Entry = $entry; Text = (($kept -join "`n").TrimEnd() + "`n") })
            }
            else {
                $items.Add(@{ Path = $file.FullName; Entry = $entry })
            }
        }
    }
    return $items
}

function New-PracticeKits {
    $downloads = Join-Path $src 'downloads'
    if (Test-Path $downloads) { Remove-Item $downloads -Recurse -Force }
    New-Item -ItemType Directory -Force $downloads | Out-Null
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $all = New-Object System.Collections.Generic.List[object]
    foreach ($book in $books) {
        if (-not (Test-KitReady $book)) { continue }
        $items = Get-KitItems (Join-Path $root $book.Dir)
        if ($kitOf[$book.Dir].Build -eq 'split') { $items = Get-SplitKit (Join-Path $root $book.Dir) $book }
        $zip = [System.IO.Compression.ZipFile]::Open((Join-Path $downloads "$($book.Dir)-practice.zip"), 'Create')
        try {
            foreach ($item in $items) {
                Add-ZipEntry $zip $item
                $all.Add($item)
            }
        }
        finally { $zip.Dispose() }
    }
    if ($all.Count -gt 0) {
        $zip = [System.IO.Compression.ZipFile]::Open((Join-Path $downloads 'rust-course-practice.zip'), 'Create')
        try {
            foreach ($item in $all) { Add-ZipEntry $zip $item }
        }
        finally { $zip.Dispose() }
    }
    # Отдельным файлом лежит общий архив всего курса — в счёт модулей он не входит.
    $count = @(Get-ChildItem $downloads -Filter 'm??-*-practice.zip').Count
    Write-Host "Архивы задач: модулей с проверенными решениями — $count из $($books.Count)."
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
    $stuck = $null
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
                elseif ($name.TrimEnd(':') -eq 'Если застряли') {
                    # Совет для трудного модуля — цветным блоком в конце страницы, а не пунктом плана.
                    $stuck = '> [!TIP]' + "`n" + '> **Если застряли.**' + ($rest -replace '^[:：]\s*', '')
                    continue
                }
            }
            $out.Add($line)
        }
    }
    while ($out.Count -gt 2 -and $out[$out.Count - 1] -eq '') { $out.RemoveAt($out.Count - 1) }
    if ($exam) {
        if ($Public) { $out.Add("- **Экзамен:** [вопросы, практические задачи и ответы]($($exam.File.Name))") }
        else {
            $line = "- **Экзамен:** [вопросы и задачи]($($exam.File.Name))"
            if ($answers) { $line += ", [ответы]($($answers.File.Name))" }
            $out.Add($line)
        }
    }
    else {
        $out.Add('- **Экзамен:** вопросы и практические задачи *(готовится)*')
    }
    # Сколько уроков написано и где лежат их задачи, — служебные сведения: они для автора.
    if ($planned -gt 0 -and -not $Public) {
        $out.Add('')
        if ($written -lt $planned) { $out.Add("Написано уроков: $written из $planned, остальные готовятся.") }
        else { $out.Add("Написано уроков: $written из $planned.") }
    }
    if ($written -gt 0 -and -not $Public) {
        $out.Add('')
        $out.Add('Задачи к урокам лежат в папке `practice` этого модуля. Как с ними работать — описано в разделе «Практика» каждого урока.')
    }
    # Где взять задачи модуля для работы на своём компьютере, — в обеих версиях сайта.
    if ($written -gt 0 -and (Test-Path (Join-Path $src "downloads\$($book.Dir)-practice.zip"))) {
        $out.Add('')
        $out.Add('> [!TIP]')
        $kitLine = "> **Задачи модуля — в архиве.** Скачайте [архив задач модуля](../downloads/$($book.Dir)-practice.zip) или [архив всего курса](../downloads/rust-course-practice.zip), распакуйте и откройте $(Get-KitWhere $book.Dir): команды ``cargo test …`` из уроков проверяют задачи в ней.$(Get-KitCaveat $book.Dir)"
        $out.Add($kitLine)
    }
    elseif ($written -gt 0 -and $needsLocalTasks[$book.Dir]) {
        # Пояснение нужно, только если в модуле есть задачи, которые не проверить кнопкой
        # (например, заготовка не компилируется, пока задача не решена).
        $out.AddRange([string[]](New-NoKitNote $book.Dir))
    }
    if ($stuck) { $out.Add(''); $out.Add($stuck) }
    $out.Add('')
    return ($out -join "`n")
}

# --- 5. Записать копии в site\src ---------------------------------------------

# Умения урока — пункты списка «Что вы теперь умеете». Порядок тот же, что у галочек
# на странице урока: состояние галочек хранится по номеру пункта.
function Get-Skills($text) {
    $section = [regex]::Match($text, '(?ms)^### Что вы теперь умеете\b.*?(?=^## |\z)')
    if (-not $section.Success) { return @() }
    $items = New-Object System.Collections.Generic.List[string]
    foreach ($item in [regex]::Matches($section.Value, '(?m)^- \[[ xX]\] (.+)$')) {
        $label = $item.Groups[1].Value.Trim()
        $label = $label -replace '`', ''
        $label = [regex]::Replace($label, '\[([^\]]+)\]\([^)]*\)', '$1')
        $label = $label -replace '\*\*', ''
        $items.Add($label)
    }
    return $items
}

New-PracticeKits

# Страницы ответов к экзаменам, превращённые в заметку-переход: не для поисковиков.
$stubPages = New-Object System.Collections.Generic.List[string]
# Умения уроков по модулям: модуль → уроки (адрес и список умений).
$skillsCatalog = New-Object System.Collections.Generic.List[object]
foreach ($book in $books) {
    $skillsLessons = New-Object System.Collections.Generic.List[object]
    $targetDir = Join-Path $src $book.Dir
    New-Item -ItemType Directory -Force $targetDir | Out-Null
    # Ответы к экзамену показываются на странице экзамена — тем же блоком, что открывается после теста.
    $answersText = $null
    $examPage = $null
    foreach ($page in $book.Pages) {
        if ($page.Kind -eq 'exam') { $examPage = $page }
        if ($page.Kind -eq 'answers') {
            $answersText = $page.Text
            if ($Public) { $answersText = Apply-PublicRewrite $answersText "$($book.Dir)/$($page.File.Name)" }
            $answersText = Convert-Page $answersText $page.File.DirectoryName
        }
    }
    foreach ($page in $book.Pages) {
        $pageText = $page.Text
        if ($Public) { $pageText = Apply-PublicRewrite $pageText "$($book.Dir)/$($page.File.Name)" }
        $pageText = Convert-Page $pageText $page.File.DirectoryName
        if ($page.Kind -eq 'answers' -and $Public) {
            $pageText = "# $($page.Title)`n`nОтветы и разбор практических задач — на странице [экзамена]($($examPage.File.Name)). Они открываются после того, как вы ответите на все вопросы экзамена."
            $stubPages.Add("$($book.Dir)/exam-answers.html")
        }
        elseif ($page.Kind -ne 'answers') {
            $pageText = Add-Practice $pageText $page $book
            if ($page.Kind -eq 'lesson') { $pageText = Add-QuizLock $pageText }
            if ($page.Kind -eq 'exam' -and $null -ne $answersText) {
                $pageText = $pageText.TrimEnd() + "`n`n" + (New-AnswersBlock $answersText)
            }
        }
        Write-Text (Join-Path $targetDir $page.File.Name) $pageText
        if ($page.Kind -eq 'lesson') {
            # Умения урока — для карты умений на главной (site\course.js).
            $skillsLessons.Add([ordered]@{ url = "$($book.Dir)/$($page.File.BaseName).html"; skills = @(Get-Skills $pageText) })
        }
    }
    $skillsCatalog.Add([ordered]@{ title = $titleOf[$book.Number]; lessons = $skillsLessons })
    Write-Text (Join-Path $targetDir 'index.md') (New-ModulePage $book)
}
# Список умений всех уроков: главная показывает по нему, что читатель уже отметил.
if ($skillsCatalog.Count -gt 0) {
    # JSON собирается построчно: ConvertTo-Json в Windows PowerShell 5.1 на такой
    # структуре (список списков) падает с ошибкой «Типы аргумента не совпадают».
    $jsonModules = New-Object System.Collections.Generic.List[string]
    foreach ($module in $skillsCatalog) {
        $jsonLessons = New-Object System.Collections.Generic.List[string]
        foreach ($lesson in $module.lessons) {
            $jsonSkills = @($lesson.skills | ForEach-Object { ConvertTo-Json -InputObject ([string]$_) -Compress })
            $jsonLessons.Add('{"url":' + (ConvertTo-Json -InputObject ([string]$lesson.url) -Compress) + ',"skills":[' + ($jsonSkills -join ',') + ']}')
        }
        $jsonModules.Add('{"title":' + (ConvertTo-Json -InputObject ([string]$module.title) -Compress) + ',"lessons":[' + ($jsonLessons -join ',') + ']}')
    }
    [System.IO.File]::WriteAllText((Join-Path $src 'skills.json'), '[' + ($jsonModules -join ',') + "]`n", $utf8)
}
foreach ($name in @($rootTexts.Keys)) {
    $rootText = $rootTexts[$name]
    if ($Public) { $rootText = Apply-PublicRewrite $rootText $name }
    if ($name -eq 'program.md') {
        # Раздел «Сайт курса» написан для читателей файла README; на самом сайте он ни о чём.
        $rootText = [regex]::Replace($rootText, '(?ms)^## Сайт курса\n.*?(?=^## |\z)', '')
    }
    Write-Text (Join-Path $src $name) (Convert-Page $rootText $root)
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
if ($hasIntro) { $lines.Add('- [Главная](intro.md)') }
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
        # В публичной версии страницы ответов нет в оглавлении: ответы — на странице экзамена.
        if ($Public -and $page.Kind -eq 'answers') { continue }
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

# --- 7a. Поиск по сайту (Pagefind) ----------------------------------------------
# Встроенный поиск mdBook отключён (book.toml): его индекс — один файл около 20 МБ,
# к тому же перестраиваемый заново в браузере читателя. Pagefind собирает индекс
# при сборке и делит его на части: читатель подгружает только нужные. Индексируется
# содержимое <main> страниц уроков и модулей; блоки кода, спойлеры решений и ответов,
# скрытые тесты и служебные страницы (печать, оглавление, 404, копия главной) в индекс
# не входят. Окно поиска открывает site\course.js.
$pagefindVersion = '1.6.0'
if ($code -eq 0 -and -not $Serve) {
    $bookOut = Join-Path $site 'book'
    $rxMain = New-Object System.Text.RegularExpressions.Regex('<main>')
    foreach ($file in (Get-ChildItem $bookOut -Recurse -File -Filter '*.html')) {
        $rel = $file.FullName.Substring($bookOut.Length).TrimStart('\', '/').Replace('\', '/')
        $isContent = ($rel -match '^m\d\d-[^/]+/.+\.html$') -or $rel -eq 'intro.html' -or $rel -eq 'program.html'
        if (-not $isContent) { continue }
        $html = [System.IO.File]::ReadAllText($file.FullName)
        if ($rxMain.IsMatch($html)) {
            # Название результата поиска — текст первого <h1> внутри <main>. Без этой пометки
            # Pagefind берёт первый <h1> страницы — название сайта в шапке, и все результаты
            # называются одинаково. Пометка стоит на <main>: заголовок остаётся в индексе
            # как обычный текст (он же служит подрезультатом — поэтому название урока,
            # в котором есть слово запроса, встречается в результате дважды).
            $mainAt = $html.IndexOf('<main>', [StringComparison]::Ordinal)
            $h1At = $html.IndexOf('<h1', $mainAt, [StringComparison]::Ordinal)
            $h1End = $html.IndexOf('</h1>', $h1At, [StringComparison]::Ordinal)
            $meta = ''
            if ($h1At -ge 0 -and $h1End -ge 0 -and $h1At -lt $html.IndexOf('</main>', $mainAt, [StringComparison]::Ordinal)) {
                $title = [System.Net.WebUtility]::HtmlDecode([regex]::Replace($html.Substring($h1At, $h1End - $h1At), '<[^>]+>', '')).Trim()
                # Страница программы собрана из README репозитория и начинается названием курса.
                if ($rel -eq 'program.html') { $title = 'Программа курса' }
                $title = $title.Replace('&', '&amp;').Replace('"', '&quot;').Replace('<', '&lt;').Replace('>', '&gt;')
                $meta = ' data-pagefind-meta="title:' + $title + '"'
            }
            $html = $html.Insert($mainAt + 5, ' data-pagefind-body=""' + $meta)
        }
        $html = [regex]::Replace($html, '<pre(?=[ >])', '<pre data-pagefind-ignore')
        $html = [regex]::Replace($html, '<details class="(rc-solution|rc-answers)', '<details data-pagefind-ignore class="$1')
        $html = [regex]::Replace($html, '<script type="text/plain" class="rc-tests">', '<script type="text/plain" class="rc-tests" data-pagefind-ignore>')
        $html = [regex]::Replace($html, '<nav class="nav-wrapper"', '<nav class="nav-wrapper" data-pagefind-ignore>')
        [System.IO.File]::WriteAllText($file.FullName, $html, $utf8)
    }
    $npx = Get-Command npx -ErrorAction SilentlyContinue
    if ($null -eq $npx) {
        Write-Host 'Внимание: не найдена команда npx (Node.js) — поиск по сайту не построен.'
    }
    else {
        # Журнал Pagefind идёт в поток ошибок — как у mdBook, на время запуска режим смягчаем.
        $ErrorActionPreference = 'Continue'
        Push-Location $root
        try {
            & $npx.Source --yes "pagefind@$pagefindVersion" --site $bookOut 2>&1 | ForEach-Object { "$_" }
            $pagefindCode = $LASTEXITCODE
        }
        finally {
            Pop-Location
            $ErrorActionPreference = 'Stop'
        }
        if ($pagefindCode -ne 0 -or -not (Test-Path (Join-Path $bookOut 'pagefind\pagefind.js'))) {
            Write-Host "Внимание: Pagefind не построил поиск (код $pagefindCode)."
        }
    }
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
    $describeOf[''] = 'Rust: с нуля до профессионала — практический курс языка Rust для начинающих: уроки, задачи с автоматической проверкой, проекты и экзамены.'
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
        # Страница ответов к экзамену в публичной версии — заметка-переход: поисковикам она не нужна.
        if ($noindexPages -contains $rel -or $stubPages.Contains($rel)) {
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
