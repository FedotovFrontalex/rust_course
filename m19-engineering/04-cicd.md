# 19.4. CI/CD

**Модуль:** 19. Инженерные практики · **Урок 4 из 7**  
**Предыдущий урок:** [19.3. Безопасность зависимостей](03-dependency-security.md) · **Следующий:** [19.5. Кроссплатформенность](05-cross-platform.md)

## Цель урока

После этого урока вы сможете:

- объяснять, что даёт CI: одинаковая проверка на каждый коммит вместо «на моей машине работало»;
- читать анатомию workflow GitHub Actions: `on`, `jobs`, `runs-on`, `steps`, `uses`;
- собирать типовой Rust-пайплайн: `cargo fmt --check`, `clippy -D warnings`, `test`, матрица ОС;
- кэшировать сборку крейтом-действием `rust-cache` и объяснять, что попадает в кэш;
- описывать релизный пайплайн: `dist` генерирует workflow, тег собирает GitHub Release.

## Теория

### Зачем CI

CI (continuous integration) — постоянная интеграция: каждое изменение кода проходит один и тот же набор проверок на чистой машине. Вместо «у меня тесты зелёные, у него красные» появляется арбитр — одинаковый для всех. Для Rust-проекта типовой набор:

| Шаг | Команда | Что ловит |
|---|---|---|
| стиль | `cargo fmt --check` | отклонения от форматирования rustfmt |
| линтер | `cargo clippy --all-targets -- -D warnings` | подозрительный код; `-D warnings` делает предупреждения ошибкой |
| тесты | `cargo test --all-features` | поведение во всех конфигурациях |
| сборка | `cargo build --release` | что релизный бинарник собирается |

Проверки из предыдущих уроков встраиваются сюда же: `cargo semver-checks` перед публикацией (урок 19.1), `cargo audit` и `cargo deny check` (урок 19.3) — на релизе и по расписанию.

### Анатомия workflow

GitHub Actions читает YAML-файлы из каталога `.github/workflows/`. Ключевые части:

- `on:` — когда запускать: `push` в ветку, `pull_request`;
- `jobs:` — независимые работы; `runs-on:` — машина: `ubuntu-latest`, `windows-latest`, `macos-latest`;
- `steps:` — шаги; `uses:` — чужое действие (action), `run:` — команда;
- `strategy.matrix:` — матрица: одна работа клонируется на каждую комбинацию значений.

Матрица — то, ради чего Rust-проектам нужна CI: три ОС × два тулчейна — шесть конфигураций из одного YAML.

### Кэш сборки

Каждый запуск CI собирает зависимости с нуля — минуты на чистой машине. Действие `Swatinem/rust-cache@v2` кэширует `~/.cargo` и `target/` по ключу от `Cargo.lock`: зависимости пересобираются только при изменении манифеста. Экономия — минуты на каждый запуск; правило: кэш ставят **после** установки тулчейна и **до** первой команды `cargo`.


### Релизный пайплайн

CI проверяет код; CD (continuous delivery) — доводит его до пользователя. Для Rust-приложений основной инструмент — крейт `cargo-dist` 0.34.0 (его команда теперь называется `dist`, проект axo): после `dist init` в `.github/workflows/` появляется `release.yml`, реализующий полный цикл plan → build → host → publish → announce. Дальше релиз выглядит так:

```console
$ git tag "v1.2.0"
$ git push --tags
```

По тегу workflow поднимает машины под каждую платформу, собирает бинарники, tarball-ы и установщики, и выкладывает GitHub Release. Крейт `cargo-dist` на crates.io — это CLI-инструмент, а не зависимость: в `[dependencies]` он не попадает.

Публикация крейта на crates.io из CI — тоже вариант: токен задаётся секретом репозитория и передаётся переменной окружения `CARGO_REGISTRY_TOKEN` (так Cargo читает токен crates.io; в файле конфига то же значение живёт в `[registries.crates-io] token`). Секреты GitHub шифруются и не попадают в журналы — токен из урока 19.2 в CI не светится.

> **Запомните.** CI — это не «ещё одна вещь», а замена спора «у кого красные тесты» одним одинаковым арбитром. Релиз — не вечер ритуалов, а `git tag` и `git push`.

## Примеры

Инструменты урока — YAML workflow и команды Git; крейтов в `[dependencies]` урока нет.

### Пример 1. Типовой ci.yml

```yaml
name: ci

on:
  push:
    branches: [main]
  pull_request:

jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test --all-features
```

Разберите по строкам:

- `on: push` и `pull_request` — проверка на каждый коммит в `main` и на каждый PR;
- `matrix.os` — одна работа `test` клонируется на три ОС: три зелёных галочки вместо одной;
- `runs-on: ${{ matrix.os }}` — подстановка значения матрицы в имя машины;
- `actions/checkout@v7` — checkout репозитория; фиксирование по мажорному тегу, как каретка у зависимостей (урок 19.1);
- `dtolnay/rust-toolchain@stable` — установка тулчейна: одно действие вместо ручной установки rustup;
- порядок действий: checkout → тулчейн → кэш → команды; кэш после тулчейна — иначе нечего кэшировать;
- `cargo clippy --all-targets -- -D warnings` — линтер по всем целям (тесты, примеры, бенчмарки), предупреждения блокируют сборку.

### Пример 2. Релиз по тегу

```console
$ dist init
$ git add . && git commit -m "release: настройка dist"
$ git tag "v1.2.0"
$ git push --tags
```

```text
GitHub Release v1.2.0
├─ parser-opt-1.2.0-x86_64-pc-windows-msvc.zip
├─ parser-opt-1.2.0-x86_64-unknown-linux-gnu.tar.xz
└─ parser-opt-1.2.0-aarch64-apple-darwin.tar.xz
```

Разберите по строкам:

- `dist init` — генерация конфига и `release.yml`: план, сборка, хостинг, публикация, объявление;
- релиз — это тег: workflow ждёт тег вида `v1.2.0` и только тогда поднимает машины;
- под каждую платформу — свой артефакт с именем `имя-версия-цель` (урок 19.5 о целевых тройках);
- весь релиз из четырёх команд — потому что остальное делает workflow, а не человек.


## Практика

Задачи — в файле `practice/src/lesson_04.rs`. Проверка — из папки `m19-engineering/practice`: `cargo test lesson_04`. Крейты — стандартная библиотека. Задача 5 — со звёздочкой.

### Задача 1. Этап шага CI

Напишите `stage_for(step: &str) -> &'static str`: `fmt` — «стиль», `clippy` — «линтеры», `test` — «тесты», `build` — «сборка», прочие — «неизвестный шаг».

**Ожидаемый результат:** `stage_for("clippy")` — «линтеры»; `stage_for("bench")` — «неизвестный шаг».

**Подсказка:** `match step` с образцами строк.

### Задача 2. Число работ матрицы

Напишите `matrix_job_count(oses: &[&str], toolchains: &[&str]) -> usize`: сколько конфигураций даст матрица ОС × тулчейн. Пустой список — ноль работ.

**Ожидаемый результат:** три ОС и два тулчейна — `6`; пустые ОС — `0`.

**Подсказка:** длина первого списка, умноженная на длину второго.

### Задача 3. Имя артефакта релиза

Напишите `release_asset_name(name: &str, version: &str, target: &str) -> String`: имя архива — `{name}-{version}-{target}.zip`.

**Ожидаемый результат:** `release_asset_name("parser-opt", "1.2.0", "x86_64-pc-windows-msvc")` — `"parser-opt-1.2.0-x86_64-pc-windows-msvc.zip"`.

**Подсказка:** `format!` с тремя подстановками через дефис.

### Задача 4. Блокирующие шаги

Напишите `pipeline_ok(failed: &[&str]) -> bool`: пайплайн зелёный, если не упало ни одного блокирующего шага. Блокирующие — `fmt`, `clippy`, `test`; падение `doc` пайплайн не красит.

**Ожидаемый результат:** `pipeline_ok(&["test"])` — `false`; `pipeline_ok(&["doc"])` — `true`; `pipeline_ok(&[])` — `true`.

**Подсказка:** `failed.iter().any(|s| matches!(s.as_str()...))` — нет ни одного блокирующего.

### Задача 5 со звёздочкой. Пропущенные шаги

Напишите `pipeline_failures(required: &[&str], passed: &[&str]) -> Vec<String>`: шаги из `required`, которых нет среди `passed`, — что упало или не добежало. Порядок — как в `required`.

**Ожидаемый результат:** `required = ["fmt", "clippy", "test", "build"]`, `passed = ["fmt", "test"]` — `["clippy", "build"]`; всё пройдено — пустой список.

**Подсказка:** `filter` по `!passed.contains(step)` и `map` в `String`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что даёт CI проекту?

а) более быстрый компилятор  
б) одинаковую проверку каждого изменения на чистой машине  
в) бесплатное хостинг  
г) автогенерацию документации

**2.** Где живут workflow GitHub Actions?

а) в корне репозитория  
б) в `.github/workflows/`  
в) в `Cargo.toml`  
г) в `target/`

**3.** Что делает `strategy.matrix`?

а) кэширует сборку  
б) клонирует работу на каждую комбинацию значений  
в) запускает тесты  
г) чинит конфликты слияния

**4.** Какая команда делает предупреждения clippy ошибками?

а) `cargo clippy --warnings`  
б) `cargo clippy -- -D warnings`  
в) `cargo clippy --fix`  
г) `cargo lint`

**5.** Что кэширует `Swatinem/rust-cache`?

а) исходники  
б) `~/.cargo` и `target/` по ключу от `Cargo.lock`  
в) бинарники релиза  
г) git-историю

**6.** В каком порядке ставят действия в шаге?

а) кэш, тулчейн, checkout  
б) checkout, тулчейн, кэш  
в) тулчейн, checkout, кэш  
г) порядок не важен

**7.** Что запускает релизный workflow `dist`?

а) каждый коммит  
б) git-тег вида `v1.2.0`  
в) каждую неделю  
г) вручную

**8.** Что генерирует `dist init`?

а) тесты  
б) конфиг и `release.yml` с циклом plan → build → host → publish → announce  
в) changelog  
г) токен

**9.** Как передать токен crates.io в CI безопасно?

а) записать в `Cargo.toml`  
б) секретом репозитория, прокинув в `CARGO_REGISTRY_TOKEN`  
в) комментарием в workflow  
г) никак

**10.** Открытый вопрос. Ваш репозиторий рос: три ОС в матрице, кэш, релизы по тегам, публикация крейта из CI. Опишите полный `ci.yml` + релизный поток: какие работы, в каком порядке действия, где секреты и что делает `dist`.


## Итоги

### Шпаргалка

| Часть workflow | Что делает |
|---|---|
| `.github/workflows/*.yml` | описание пайплайна |
| `on: push / pull_request` | когда запускать |
| `strategy.matrix` | конфигурации: ОС × тулчейн |
| `runs-on: ubuntu-latest` | машина работы |
| `uses: actions/checkout@v7` | чужое действие, фиксация по мажорному тегу |
| `uses: Swatinem/rust-cache@v2` | кэш `~/.cargo` и `target/` по `Cargo.lock` |
| `cargo clippy -- -D warnings` | предупреждения = ошибки |
| `dist init` | генерация релизного `release.yml` |
| `git tag v1.2.0` + push | запуск релиза: план, сборка, GitHub Release |
| `CARGO_REGISTRY_TOKEN` | секрет для публикации крейта из CI |

### Что вы теперь умеете

- [ ] собирать типовой Rust-пайплайн: fmt, clippy, test на матрице ОС;
- [ ] объяснять каждую часть workflow и порядок действий с кэшем;
- [ ] кэшировать сборку `rust-cache`-ом и объяснять ключ кэша;
- [ ] описывать релизный цикл `dist`: от тега до GitHub Release;
- [ ] прокидывать токен публикации секретом, а не файлом;
- [ ] находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| GitHub Actions | [GitHub Docs: Understanding GitHub Actions](https://docs.github.com/actions/learn-github-actions/understanding-github-actions) |
| Кэш сборки | [`rust-cache`](https://github.com/Swatinem/rust-cache) |
| Тулчейн в CI | [`dtolnay/rust-toolchain`](https://github.com/dtolnay/rust-toolchain) |
| Релизные бинарники | [`cargo-dist`](https://github.com/axodotdev/cargo-dist) |
| Токен реестра | [Cargo Book: Configuration](https://doc.rust-lang.org/cargo/reference/config.html) |
| Матрица | [GitHub Docs: Using a matrix](https://docs.github.com/actions/writing-workflows/choosing-what-your-workflow-does/running-variations-of-jobs-in-a-workflow) |

---

<details><summary>Ответы на тест</summary>

**1.** б) — CI даёт одинаковый арбитр: каждое изменение проходит одни и те же проверки на чистой машине, спор «у кого красные тесты» исчезает (урок 19.4).

**2.** б) — workflow-файлы лежат в каталоге `.github/workflows/` репозитория (урок 19.4).

**3.** б) — матрица клонирует работу на каждую комбинацию значений: три ОС × два тулчейна — шесть конфигураций из одного YAML (урок 19.4).

**4.** б) — `-D warnings` после `--` повышает уровень предупреждений до ошибки: сборка падает на любом предупреждении clippy (уроки 19.4 и 10.4).

**5.** б) — `rust-cache` кэширует каталоги Cargo и `target/` с ключом от `Cargo.lock`: зависимости пересобираются только при изменении манифеста (урок 19.4).

**6.** б) — checkout (нужны исходники) → тулчейн (нужен cargo) → кэш (восстанавливает артефакты под этот тулчейн) → команды (урок 19.4).

**7.** б) — релизный workflow ждёт тег вида `v1.2.0`: по нему выполняется план, сборка и публикация GitHub Release (урок 19.4).

**8.** б) — `dist init` генерирует конфиг и `release.yml`, реализующий цикл plan → build → host → publish → announce (урок 19.4).

**9.** б) — токен хранится в секретах репозитория и передаётся в шаг как `CARGO_REGISTRY_TOKEN`: так Cargo читает токен crates.io, секрет не попадает в журналы (уроки 19.4 и 19.2).

**10.** Развёрнутый ответ. `ci.yml`: `on: push` в `main` и `pull_request`; работа `test` с матрицей по трём ОС; порядок действий checkout → `dtolnay/rust-toolchain@stable` → `Swatinem/rust-cache@v2`; шаги `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-features`, `cargo build --release`. Отдельно — `audit.yml` по расписанию с `cargo audit` и `cargo deny check` (урок 19.3). Релиз: `dist init` один раз, дальше `git tag v1.2.0 && git push --tags` — `release.yml` собирает бинарники под платформы и публикует GitHub Release; публикация крейта — работа с секретом `CARGO_REGISTRY_TOKEN` и `cargo publish` (уроки 19.1–19.4).

</details>
