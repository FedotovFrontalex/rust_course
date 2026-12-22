# Проект модуля 10. «Настройки под тестами»

**Модуль:** 10. Тестирование и качество · **Проект**  
**Предыдущий урок:** [10.7. Тесты в реальном проекте](07-real-project-tests.md) · **Дальше:** [Экзамен по модулю 10](exam.md)

## Постановка

Библиотека `settings` из проекта Модуля 9 работает: разбор, поиск, запись, документация. Проверяют её шесть модульных тестов — и только изнутри. Так бывает в каждом настоящем проекте: код написан, а уверенности в нём мало, потому что тесты видят внутренности, а не то, чем пользуется разработчик.

В этом проекте код библиотеки не меняется вообще. Вы работаете инженером по качеству: окружаете готовую библиотеку проверками на всех уровнях и показываете числами, что она надёжна и достаточно быстра.

```text
settings
|-- .config
|   `-- nextest.toml      настройки cargo-nextest
|-- benches
|   `-- parse.rs          замеры Criterion
|-- src                   библиотека из Модуля 9 — без изменений
|   |-- lib.rs
|   |-- value.rs
|   |-- error.rs
|   `-- parser.rs
|-- tests
|   |-- common
|   |   `-- mod.rs        образцы для тестовых файлов
|   |-- api.rs            сценарии открытого интерфейса
|   |-- errors.rs         каждая ошибка разбора — со своей строкой
|   |-- properties.rs     тесты свойств на случайных данных
|   `-- round_trip.rs     запись и повторное чтение
`-- Cargo.toml
```

Проект собирает приёмы всего модуля:

- интеграционные тесты — сценарии открытого интерфейса и общие образцы (урок 10.2);
- тесты свойств на случайных данных (урок 10.4);
- бенчмарки Criterion на входах разного размера (урок 10.5);
- статический анализ и покрытие (урок 10.6);
- изоляция тестов, `cargo-nextest` и честная оценка нестабильности (урок 10.7).

Главная идея проекта: **тесты описывают поведение, а не устройство.** Ни один новый тест не заглядывает в приватные поля и внутренние модули. Библиотеку можно переписать заново — и тесты останутся в силе.

## Что понадобится

- Готовая библиотека `settings` из Модуля 9. Папка `project/` этого модуля содержит её исходники без изменений — четыре файла в `src/`.
- Крейты `proptest` и `criterion` как зависимости для тестов (уроки 10.4 и 10.5).
- По желанию — инструменты `cargo-llvm-cov` и `cargo-nextest` (уроки 10.6 и 10.7). Без них этапы 8 и 9 пропускаются, всё остальное работает.

## Как работать

Проект — пошаговый разбор «делаем вместе». Скопируйте свой проект Модуля 9 или возьмите папку `project/` этого модуля за основу и добавляйте файлы по этапам. После каждого этапа запускайте `cargo test`: тесты должны оставаться зелёными.

## Этап 1. Манифест

Манифест меняется в трёх местах. Версия поднята до `0.2.0`: набор тестов и бенчмарков — это новое состояние проекта. Появились зависимости для тестов: `proptest` для свойств и `criterion` для замеров. Объявлена цель-бенчмарк `parse` — файл `benches/parse.rs` со своим `main` от Criterion (урок 10.5).

**Файл `Cargo.toml`**

```toml
[package]
name = "settings"
version = "0.2.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"

[dev-dependencies]
criterion = "0.8"
proptest = "1"

[[bench]]
name = "parse"
harness = false
```

Таблица линтов переехала из Модуля 9 без изменений. Теперь она относится и к тестам: функция в тесте, которая вызывает `expect`, опишет это в разделе `# Panics`, если она открытая. Закрытые тестовые функции атрибут не затрагивает.

## Этап 2. Общие образцы

Двум тестовым файлам нужны одни и те же настройки. Образец лежит в одном месте — в подпапке `tests/common/` (урок 10.2):

**Файл `tests/common/mod.rs`**

```rust,ignore
//! Образцы для интеграционных тестов библиотеки `settings`.

use settings::Settings;

/// Текст с корневым параметром и двумя секциями.
pub fn sample_text() -> &'static str {
    concat!(
        "title = \"демонстрация\"\n\n",
        "[server]\nport = 8080\nhost = localhost\n\n",
        "[app]\ndebug = true\nretries = 3\n"
    )
}

/// Настройки, разобранные из `sample_text`.
pub fn sample() -> Settings {
    Settings::parse(sample_text()).expect("образец должен разбираться")
}
```

Функция `sample` разбирает образец и останавливается паникой, если он внезапно перестал читаться: сломанный образец должен ломать все тесты разом, а не прятаться за `unwrap` в каждом.

Правило изоляции: `mod common;` объявляют только в тех файлах, которые действительно пользуются образцом. Неиспользованные функции в файле `tests/common/mod.rs` дали бы предупреждение о мёртвом коде.

## Этап 3. Сценарии интерфейса

Первый файл проверяет библиотеку так, как это делала бы программа, которая её подключила. Ни одного внутреннего имени: только `Settings`, типы ошибек из корня крейта и их сообщения.

**Файл `tests/api.rs`**

```rust,ignore
//! Сценарии открытого интерфейса: глазами программы, которая подключает библиотеку.

mod common;

use common::sample;
use settings::Settings;

#[test]
fn reads_values_of_every_type() {
    let settings = sample();

    assert_eq!(settings.get::<i64>("server.port"), Ok(8080));
    assert_eq!(settings.get::<bool>("app.debug"), Ok(true));
    assert_eq!(settings.get("server.host"), Ok(String::from("localhost")));
    assert_eq!(settings.get("title"), Ok(String::from("демонстрация")));
}

#[test]
fn missing_and_invalid_keys_are_told_apart() {
    let settings = sample();

    let missing = settings.get::<i64>("app.timeout").expect_err("параметра нет");
    assert_eq!(missing.to_string(), "параметр «app.timeout» не найден");

    let invalid = settings.get::<i64>("a.b.c").expect_err("имя с двумя точками");
    assert_eq!(invalid.to_string(), "некорректное имя ключа «a.b.c»");
    assert!(settings.raw("").is_err());
}

#[test]
fn wrong_type_names_both_types() {
    let settings = sample();

    let error = settings.get::<i64>("server.host").expect_err("это текст");

    assert_eq!(
        error.to_string(),
        "неверный тип: ожидалось: целое число; найдено: текст"
    );
    let cause = std::error::Error::source(&error).expect("у ошибки есть причина");
    assert_eq!(cause.to_string(), "ожидалось: целое число; найдено: текст");
}

#[test]
fn set_creates_sections_and_replaces_values() {
    let mut settings = Settings::default();

    settings.set("server.port", 9000_i64).expect("ключ корректен");
    settings.set("server.port", 9001_i64).expect("ключ корректен");
    settings.set("app.debug", true).expect("ключ корректен");

    assert_eq!(settings.get::<i64>("server.port"), Ok(9001));
    assert_eq!(
        settings.section_names().collect::<Vec<_>>(),
        ["app", "server"]
    );

    let error = settings.set("bad..key", 1_i64).expect_err("имя с двумя точками");
    assert_eq!(error.to_string(), "некорректное имя ключа «bad..key»");
}

#[test]
fn lists_sections_and_entries_in_order() {
    let settings = sample();

    assert_eq!(
        settings.section_names().collect::<Vec<_>>(),
        ["app", "server"]
    );

    let mut app = settings.entries("app").expect("секция есть");
    let first = app.next().map(|(key, value)| (key, format!("{value:?}")));
    assert_eq!(first, Some(("debug", String::from("Flag(true)"))));
    let second = app.next().map(|(key, value)| (key, format!("{value:?}")));
    assert_eq!(second, Some(("retries", String::from("Number(3)"))));
    assert_eq!(app.next(), None);
    assert!(settings.entries("no-such-section").is_none());
}

#[test]
fn root_parameters_come_first_in_the_text() {
    let text = sample().to_text();

    assert!(
        text.starts_with("title = \"демонстрация\"\n\n[app]\n"),
        "{text}"
    );
    assert!(text.ends_with("port = 8080\n\n"), "{text}");
}
```

Что закрепляет каждый тест:

- `reads_values_of_every_type` — все три вида значений читаются в нужном типе: число, флаг, текст;
- `missing_and_invalid_keys_are_told_apart` — две разные ошибки доступа различаются по сообщению: «не найден» и «некорректное имя»;
- `wrong_type_names_both_types` — ошибка типа называет и ожидаемое, и найденное, а метод `source` типажа `Error` отдаёт её причину;
- `set_creates_sections_and_replaces_values` — запись создаёт секцию, повторная запись заменяет значение, некорректное имя отвергается;
- `lists_sections_and_entries_in_order` — секции и параметры идут по алфавиту;
- `root_parameters_come_first_in_the_text` — при записи корневые параметры идут первыми.

Обратите внимание на `format!("{value:?}")`: значение сравнивается по отладочной печати, без разбора перечисления `Value`. Перечисление закрыто атрибутом `non_exhaustive` (урок 9.5), и тест не пытается обойти это ограничение.

## Этап 4. Ошибки — по таблице

У разбора семь причин отказа. Каждая проверяется своим случаем — все случаи собраны в одну таблицу:

**Файл `tests/errors.rs`**

```rust,ignore
//! Каждая причина ошибки разбора проверена отдельно: строка, причина, сообщение.

use settings::{ParseKind, Settings};

/// Склеивает строки, добавляя перевод после каждой.
fn lines(parts: &[&str]) -> String {
    parts.iter().map(|part| format!("{part}\n")).collect()
}

#[test]
fn every_parse_error_names_its_line() {
    let cases: [(&str, usize, ParseKind, &str); 7] = [
        (
            "port 8080",
            1,
            ParseKind::MissingEquals,
            "ожидалась строка «ключ = значение»",
        ),
        (
            "[server]\nname = \"открыта\n",
            2,
            ParseKind::UnclosedQuote,
            "не закрыта кавычка",
        ),
        (
            "n = 99999999999999999999",
            1,
            ParseKind::BadNumber,
            "число не помещается в диапазон i64",
        ),
        (
            "[server",
            1,
            ParseKind::BadSectionHeader,
            "некорректный заголовок секции",
        ),
        ("= 5", 1, ParseKind::BadKey, "некорректное имя ключа"),
        (
            "[server]\nport = 1\nport = 2",
            3,
            ParseKind::DuplicateKey {
                key: String::from("port"),
            },
            "ключ «port» повторяется",
        ),
        (
            "[a]\n[a]",
            2,
            ParseKind::DuplicateSection {
                name: String::from("a"),
            },
            "секция «a» повторяется",
        ),
    ];

    for (text, line, kind, description) in cases {
        let error = Settings::parse(text).expect_err("образец с ошибкой");
        assert_eq!(error.line(), line, "строка ошибки в тексте {text:?}");
        assert_eq!(error.kind(), &kind, "причина ошибки в тексте {text:?}");
        assert_eq!(error.to_string(), format!("строка {line}: {description}"));
    }
}

#[test]
fn line_numbers_count_comments_and_blanks() {
    let text = lines(&[
        "# комментарий",
        "",
        "[server]",
        "port = 8080",
        "  # ещё комментарий",
        "host",
    ]);
    let error = Settings::parse(&text).expect_err("в последней строке нет знака равенства");

    assert_eq!(error.line(), 6);
}

#[test]
fn only_the_first_error_is_reported() {
    let text = lines(&["[server]", "port", "host"]);
    let error = Settings::parse(&text).expect_err("в тексте две ошибки");

    assert_eq!(error.line(), 2);
}
```

Табличный тест из урока 10.1: одна проверка на строку таблицы, а сообщение об ошибке теста называет конкретный случай. Добавится новая причина — достаточно добавить строку.

Два теста ниже таблицы проверяют счёт строк. Комментарии и пустые строки не разбираются, но нумеруются: ошибка в шестой строке файла называется шестой, а не третьей значимой. И разбирается текст до первой ошибки: вторая ошибка в отчёт не попадает.

## Этап 5. Запись и чтение

**Файл `tests/round_trip.rs`**

```rust,ignore
//! Запись и повторное чтение: «что записали, то и прочитали» на данных, выбранных руками.

mod common;

use common::sample;
use settings::Settings;

#[test]
fn set_survives_write_and_read() {
    let mut settings = sample();
    settings.set("server.port", 9000_i64).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again, settings);
}

#[test]
fn text_with_special_characters_survives() {
    let mut settings = Settings::default();
    let tricky = "a = b, \"в кавычках\", с запятой";
    settings.set("title", tricky).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get("title"), Ok(String::from(tricky)));
}

#[test]
fn text_that_looks_like_a_value_of_another_type_stays_text() {
    let mut settings = Settings::default();
    settings.set("app.number", "42").expect("ключ корректен");
    settings.set("app.flag", "true").expect("ключ корректен");
    settings.set("app.quoted", "\"в кавычках\"").expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get("app.number"), Ok(String::from("42")));
    assert_eq!(again.get("app.flag"), Ok(String::from("true")));
    assert_eq!(again.get("app.quoted"), Ok(String::from("\"в кавычках\"")));
    assert_eq!(again, settings);
}

#[test]
fn numbers_keep_their_values() {
    let mut settings = Settings::default();
    settings.set("app.zero", 0_i64).expect("ключ корректен");
    settings.set("app.negative", i64::MIN).expect("ключ корректен");
    settings.set("app.big", i64::MAX).expect("ключ корректен");

    let again = Settings::parse(&settings.to_text()).expect("запись читается");

    assert_eq!(again.get::<i64>("app.zero"), Ok(0));
    assert_eq!(again.get::<i64>("app.negative"), Ok(i64::MIN));
    assert_eq!(again.get::<i64>("app.big"), Ok(i64::MAX));
    assert_eq!(again, settings);
}

#[test]
fn empty_settings_write_an_empty_text() {
    let settings = Settings::default();
    let text = settings.to_text();

    assert_eq!(text, "");
    assert_eq!(Settings::parse(&text), Ok(settings));
}
```

Пять случаев, выбранных руками: значение после `set`; текст со знаком равенства и кавычками внутри; текст, который выглядит как число, флаг или строка в кавычках; границы диапазона `i64`; пустые настройки. Самый ценный — третий: он ловит ошибку записи текста без кавычек, когда `42` после чтения становится числом, а `«в кавычках»` теряет свои кавычки.

## Этап 6. Свойства

Примеры из этапа 5 конечны. Свойства проверяют то же самое на данных, которые придумывает генератор:

**Файл `tests/properties.rs`**

```rust,ignore
//! Тесты свойств: инварианты библиотеки на случайных данных.

use proptest::prelude::*;
use settings::Settings;

proptest! {
    /// Разбор не паникует ни на каком тексте — хотя бы потому, что режет его по строкам.
    #[test]
    fn parse_never_panics(text in any::<String>()) {
        let _ = Settings::parse(&text);
    }

    /// Что записали через `set`, то и читается обратно.
    #[test]
    fn set_then_get_returns_the_same_number(key in "[a-z][a-z_]{0,7}", number in -1000i64..1000) {
        let mut settings = Settings::default();
        prop_assert_eq!(settings.set(&key, number), Ok(()));
        prop_assert_eq!(settings.get::<i64>(&key), Ok(number));
    }

    #[test]
    fn text_values_survive_write_and_read(text in "[^\\n]{0,40}") {
        let mut settings = Settings::default();
        settings.set("title", text.clone()).expect("ключ корректен");

        let again = Settings::parse(&settings.to_text()).expect("запись читается");

        prop_assert_eq!(again.get("title"), Ok(text));
    }

    #[test]
    fn single_line_documents_round_trip(text in "[a-z]{1,8} = (-?[0-9]{1,3}|true|false)\n") {
        let settings = Settings::parse(&text).expect("документ корректен");
        prop_assert_eq!(Settings::parse(&settings.to_text()), Ok(settings));
    }
}
```

- `parse_never_panics` — разбор не паникует ни на каком тексте: генератор не жалеет, в ход идут кириллица, эмодзи и строки из одних кавычек;
- `set_then_get_returns_the_same_number` — любое допустимое имя ключа и любое число из диапазона проходят через запись и чтение без потерь;
- `text_values_survive_write_and_read` — любой текст без переводов строк: граничное условие вынесено в стратегию, поэтому `prop_assume!` не понадобился;
- `single_line_documents_round_trip` — любой однострочный документ из букв, чисел и флагов разбирается и записывается обратно в то же состояние.

Каждый тест по умолчанию проходит 256 случаев, поэтому файл работает дольше остальных — на это уходит доля секунды.

## Этап 7. Прогон целиком

Команды выполняются из папки проекта. Библиотека не изменилась, поэтому её модульные тесты и doc-тесты проходят как раньше; к ним добавились четыре тестовых файла:

```console
$ cargo test
   Compiling settings v0.2.0 (C:\projects\settings)
    Finished `test` profile [unoptimized + debuginfo] target(s) directory in 4.37s
     Running unittests src/lib.rs (target\debug\deps\settings-3c1e9a72b5d04e16.exe)

running 6 tests
...

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/api.rs (target\debug\deps\api-6b2f4c81d0a3e597.exe)

running 6 tests
...

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/errors.rs (target\debug\deps\errors-0d7e4b2a91c3f605.exe)

running 3 tests
...

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/properties.rs (target\debug\deps\properties-c4a1f7d2e9b03a65.exe)

running 4 tests
...

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/round_trip.rs (target\debug\deps\round_trip-8b3e5c10d2a7f941.exe)

running 5 tests
...

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests settings

running 4 tests
...

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
```

Вывод сокращён, времена зависят от машины. Шесть строк `test result: ok`: модульные тесты, четыре файла из `tests/` и doc-тесты. Все вместе — двадцать восемь проверок, и ни одна не повторяет другую.

Один набор запускается по имени — так отлаживают один файл, не дожидаясь остальных:

```console
$ cargo test --test errors
```

## Этап 8. Покрытие и статический анализ

```console
$ cargo fmt
$ cargo clippy --all-targets -- -D warnings
$ cargo llvm-cov --fail-under-lines 95
```

Три команды задают три вопроса: единообразно ли, идиоматично ли, всё ли исполнено. Первые две должны молчать. Третья печатает таблицу по файлам и возвращает код ошибки, если покрытие строк ниже 95 процентов.

Что показывает таблица этого проекта: модульные тесты из Модуля 9 уже исполняли почти весь код; интеграционные тесты добавили метод `source` у `LookupError` и ветку `WrongType` с её причиной. Если какая-то строка осталась непокрытой, отчёт `--html` покажет, какая именно, — и это повод решить: написать тест или признать код недостижимым.

> **Правило.** Покрытие отвечает на вопрос «где тесты не бывали», а не «правильно ли работает код». Сто процентов не освобождают от проверки сообщений, номеров строк и граничных значений — они уже проверены выше.

## Этап 9. Прогон в nextest

Файл настроек лежит в папке `.config/` рядом с манифестом:

**Файл `.config/nextest.toml`**

```toml
# Настройки cargo-nextest для проекта.

[profile.default]
# Тест дольше десяти секунд считается медленным, через три периода он завершается.
slow-timeout = { period = "10s", terminate-after = 3 }

[profile.ci]
# На сервере сборки упавшие тесты перезапускаются дважды,
# но прошедший не с первой попытки тест считается проваленным.
retries = 2
flaky-result = "fail"
```

Профиль `default` действует при каждом запуске, профиль `ci` включают флагом `--profile ci`. Запуск:

```console
$ cargo nextest run
```

```text
Starting 24 tests across 5 binaries (24 skipped)
     PASS [ 0.002s] api reads_values_of_every_type
     PASS [ 0.001s] api wrong_type_names_both_types
     ...
     PASS [ 0.312s] properties parse_never_panics
     ...
     PASS [ 0.001s] settings tests::lists_sections_and_entries
...
    Summary [ 0.418s] 24 tests run: 24 passed, 24 skipped
```

Вывод сокращён, имена и времена условны. Отличия от `cargo test`: у каждого теста стоит его время, тесты шли по одному в процессе, doc-тестов в списке нет — для них остаётся `cargo test --doc`. Двадцать четыре теста — это все, кроме четырёх doc-тестов.

## Этап 10. Бенчмарки

Замеряют три операции: разбор документов разного размера, запись в текст, чтение одного параметра.

**Файл `benches/parse.rs`**

```rust,ignore
//! Бенчмарки библиотеки `settings`: разбор на входах разного размера,
//! запись в текст и чтение одного параметра.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use settings::Settings;
use std::hint::black_box;

/// Документ из `sections` секций с разными именами.
fn document(sections: usize) -> String {
    let mut text = String::new();
    for index in 0..sections {
        text.push_str(&format!(
            "[section{index}]\nport = 8080\nhost = localhost\n\n"
        ));
    }
    text
}

fn parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse by sections");
    for sections in [10, 100, 1000] {
        let text = document(sections);
        group.throughput(Throughput::Bytes(text.len() as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(sections),
            &text,
            |b, text| b.iter(|| Settings::parse(black_box(text))),
        );
    }
    group.finish();

    c.bench_function("to_text 100 sections", |b| {
        let settings = Settings::parse(&document(100)).expect("документ корректен");
        b.iter(|| black_box(&settings).to_text())
    });

    c.bench_function("get server.port", |b| {
        let settings = Settings::parse("[server]\nport = 8080\n").expect("документ корректен");
        b.iter(|| black_box(&settings).get::<i64>("server.port"))
    });
}

criterion_group!(benches, parsing);
criterion_main!(benches);
```

Группа `parse by sections` измеряет разбор на 10, 100 и 1000 секций. Строка `group.throughput` сообщает объём данных, и в отчёте появляется скорость обработки. Входы строятся вне замера — в функции `document`, до вызова `bench_with_input`.

```console
$ cargo bench
```

```text
Benchmarking parse by sections/10: Warming up for 3.0000 s
parse by sections/10          time:   [1.21 us 1.23 us 1.25 us]
parse by sections/100         time:   [12.1 us 12.4 us 12.6 us]
parse by sections/1000        time:   [124.3 us 126.0 us 128.1 us]
to_text 100 sections          time:   [8.9 us 9.1 us 9.3 us]
get server.port               time:   [31.1 ns 32.0 ns 33.2 ns]
```

Числа условные. Читается отчёт так: с ростом числа секций в десять раз время растёт примерно в десять раз — разбор линеен. Запись ста секций занимает единицы микросекунд, чтение параметра — десятки наносекунд. Для библиотеки настроек этого достаточно; оптимизировать здесь нечего, и бенчмарки это доказывают.

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo nextest run
$ cargo llvm-cov --fail-under-lines 95
$ cargo bench
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а остальные — без ошибок. Проверьте руками:

- изоляция: любой тест проходит один — `cargo test --test api reads_values` запускает единственный тест;
- порядок: `cargo test -- --test-threads=1` и обычный прогон дают одинаковый результат;
- тесты ловят ошибку записи: уберите кавычки в `to_text` — строку `format!("\"{inner}\"")` замените на `format!("{inner}")` — и тест `text_that_looks_like_a_value_of_another_type_stays_text` станет красным вместе со свойством `text_values_survive_write_and_read`;
- таблица ошибок: измените текст любой причины в методе `describe` — `every_parse_error_names_its_line` назовёт провалившийся случай;
- doc-тесты: nextest их не запускает — `cargo test --doc` запускает четыре;
- нестабильность: при добавлении `retries = 2` без `flaky-result` nextest молча перезапускает упавший тест; с `flaky-result = "fail"` такой тест остаётся красным.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из Модуля 9 без единого изменения и восемь новых файлов — манифест, настройки nextest, общие образцы, четыре файла тестов и бенчмарк. Двадцать восемь проверок на всех уровнях, и каждая описывает поведение, а не устройство.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Интеграционные тесты | [Книга, гл. 11.3](https://doc.rust-lang.org/book/ch11-03-test-organization.html) ([перевод](https://doc.rust-lang.ru/book/ch11-03-test-organization.html)) · [Cargo: тесты](https://doc.rust-lang.org/cargo/guide/tests.html) · [`cargo test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html) |
| Тесты свойств | [proptest: документация крейта](https://docs.rs/proptest/latest/proptest/) · [`proptest!`](https://docs.rs/proptest/latest/proptest/macro.proptest.html) · [Сохранение провалов](https://proptest-rs.github.io/proptest/proptest/failure-persistence.html) |
| Бенчмарки | [criterion: документация крейта](https://docs.rs/criterion/latest/criterion/) · [`BenchmarkGroup`](https://docs.rs/criterion/latest/criterion/struct.BenchmarkGroup.html) · [Входы разного размера](https://criterion-rs.github.io/book/user_guide/benchmarking_with_inputs.html) |
| Статический анализ и покрытие | [`cargo clippy`](https://doc.rust-lang.org/cargo/commands/cargo-clippy.html) · [Таблица `[lints]`](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section) · [cargo-llvm-cov](https://docs.rs/cargo-llvm-cov/latest/cargo_llvm_cov/) |
| cargo-nextest | [nexte.st](https://nexte.st/) · [Запуск тестов](https://nexte.st/docs/running/) · [Перезапуски и нестабильные тесты](https://nexte.st/docs/features/retries/) · [Настройка профилей](https://nexte.st/docs/configuration/) |

## Задания для самостоятельного расширения

1. **Генератор документов.** Постройте стратегию, которая выдаёт корректный документ из нескольких секций без повторов. Свойства: `parse` всегда возвращает `Ok`, а число секций совпадает с задуманным. Подсказка: `collection::vec` по нумерованным именам `section{index}` — как в бенчмарке.
2. **Мутационная проверка.** Ломайте библиотеку по одному месту за раз и следите, чтобы каждое место красило хотя бы один тест: например, замените `line.ends_with(']')` на `line.starts_with(']')` или уберите проверку повтора ключа. Подсказка: табличный тест — главный союзник; запишите список «поломка — тест» в комментарий.
3. **Покрытие ветвей.** Включите отчёт `cargo llvm-cov --html` и добейтесь, чтобы каждая ветка `match` в разборе значения исполнялась хотя бы раз. Подсказка: цитированный текст, `true`, `false`, число, нечисловой текст без кавычек — пять случаев.
4. **Таймауты в nextest.** Добавьте в профиль `default` настройку `slow-timeout` с завершением через пять секунд и проверьте её на учебном тесте с бесконечным циклом в отдельном файле. Подсказка: `#[ignore]` на время эксперимента, `cargo nextest run --run-ignored`.
5. **Базовая линия.** Сохраните замеры командой `cargo bench -- --save-baseline before`, замените `BTreeMap` на `HashMap` в `Settings` и сравните: `cargo bench -- --baseline before`. Подсказка: порядок вывода изменится — тесты об этом скажут раньше бенчмарков.
