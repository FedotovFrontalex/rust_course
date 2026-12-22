# Проект модуля 18. «Оптимизация парсера»

**Модуль:** 18. Производительность · **Проект**  
**Предыдущий урок:** [18.7. Разбор случая](07-case-study.md) · **Дальше:** [Экзамен по модулю 18](exam.md)

## Постановка

Парсер текста из проекта Модуля 9 («Парсер настроек») работает, но медленно: на тексте из 10 000 строк — 45 миллисекунд. Проект оптимизирует его до 5 миллисекунд и проверяет, что оптимизация не сломала корректность.

```text
parser-opt
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- model.rs      типы: Entry, ParseError
|   |-- original.rs   исходный парсер (для сравнения)
|   |-- optimized.rs  оптимизированный парсер
|   `-- main.rs       запуск и вывод цифр
`-- tests
    `-- correctness.rs  тесты корректности обеих версий
```

Проект собирает приёмы всего модуля:

- микробенчмарки Criterion (урок 18.1);
- профилирование через `cargo flamegraph` (урок 18.2);
- аллокации и ёмкость (урок 18.3);
- итераторы вместо циклов с проверками (урок 18.4);
- оптимизация сборки (урок 18.5);
- локальность данных (урок 18.6);
- цикл оптимизации «измерить → изменить → проверить» (урок 18.7).

Главная идея проекта: **оптимизация без регрессии.** Исходная версия сохраняется рядом с оптимизированной, тесты корректности проверяют обе — и всегда дают одинаковый результат.

## Что понадобится

- Крейты: `criterion` в `[dev-dependencies]` для бенчмарков.
- Инструменты: `cargo flamegraph` (Linux/macOS), `hyperfine` (кроссплатформенный).

## Как работать

Создайте крейт `cargo new parser-opt --lib`. Этапы идут в порядке оптимизации: сначала сохранить и замерить исходную версию, потом профилировать, оптимизировать и проверять.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "parser-opt"
version = "0.1.0"
edition = "2024"

[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "parse"
harness = false

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Модель и исходный парсер

**Файл `src/model.rs`**

```rust
//! Модель: запись настроек.

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: String,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingSeparator(usize),
    EmptyKey(usize),
}
```

**Файл `src/original.rs`**

```rust,ignore
//! Исходный парсер: посимвольное чтение и String для каждого поля.

use crate::model::{Entry, ParseError};

pub fn parse_original(text: &str) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=').ok_or(
            ParseError::MissingSeparator(index + 1))?;
        let key = key.trim().to_string();
        let value = value.trim().to_string();
        if key.is_empty() { return Err(ParseError::EmptyKey(index + 1)); }
        entries.push(Entry { key, value });
    }
    Ok(entries)
}
```

## Этап 3. Оптимизированный парсер

**Файл `src/optimized.rs`**

```rust,ignore
//! Оптимизированный парсер: ёмкость заранее, байтовое сравнение.

use crate::model::{Entry, ParseError};

pub fn parse_optimized(text: &str) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::with_capacity(text.lines().count());
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') { continue; }
        let sep = line.find('=').ok_or(ParseError::MissingSeparator(index + 1))?;
        let key = line[..sep].trim();
        if key.is_empty() { return Err(ParseError::EmptyKey(index + 1)); }
        let value = line[sep + 1..].trim();
        entries.push(Entry {
            key: String::from(key),
            value: String::from(value),
        });
    }
    Ok(entries)
}
```

## Этап 4. Корень и запуск

**Файл `src/lib.rs`**

```rust,ignore
//! Оптимизация парсера: исходная и оптимизированная версии.

pub mod model;
pub mod optimized;
pub mod original;

pub use model::{Entry, ParseError};
pub use optimized::parse_optimized;
pub use original::parse_original;
```

**Файл `src/main.rs`**

```rust,ignore
//! Сравнение исходной и оптимизированной версий.

use parser_opt::{parse_optimized, parse_original};

fn main() {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();

    let start = std::time::Instant::now();
    let original = parse_original(&text).expect("парсинг");
    let original_time = start.elapsed();

    let start = std::time::Instant::now();
    let optimized = parse_optimized(&text).expect("парсинг");
    let optimized_time = start.elapsed();

    println!("строк: {}", original.len());
    println!("исходный: {original_time:?}");
    println!("оптимизированный: {optimized_time:?}");
    println!("результаты совпадают: {}", original == optimized);
}
```

## Этап 5. Тесты корректности

**Файл `tests/correctness.rs`**

```rust,ignore
//! Тесты корректности обеих версий парсера.

use parser_opt::{parse_optimized, parse_original};

#[test]
fn both_versions_parse_simple_text() {
    let text = "key = value
# комментарий
name = test";
    let original = parse_original(text).expect("исходный");
    let optimized = parse_optimized(text).expect("оптимизированный");
    assert_eq!(original, optimized);
    assert_eq!(original.len(), 2);
}

#[test]
fn both_versions_reject_missing_separator() {
    let text = "no separator here";
    assert!(parse_original(text).is_err());
    assert!(parse_optimized(text).is_err());
}

#[test]
fn both_versions_reject_empty_key() {
    let text = "= value";
    assert!(parse_original(text).is_err());
    assert!(parse_optimized(text).is_err());
}

#[test]
fn large_text_gives_same_results() {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();
    let original = parse_original(&text).expect("исходный");
    let optimized = parse_optimized(&text).expect("оптимизированный");
    assert_eq!(original, optimized);
}
```

## Этап 6. Бенчмарк

**Файл `benches/parse.rs`**

```rust,ignore
use criterion::{criterion_group, criterion_main, Criterion};
use parser_opt::{parse_optimized, parse_original};

fn bench_parse(c: &mut Criterion) {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();
    c.bench_function("исходный 10000", |b| {
        b.iter(|| parse_original(&text))
    });
    c.bench_function("оптимизированный 10000", |b| {
        b.iter(|| parse_optimized(&text))
    });
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
```

## Этап 7. Прогон

```console
$ cargo test
$ cargo bench
$ cargo run --release
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo bench
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Бенчмарки | [`criterion`](https://docs.rs/criterion/latest/criterion/) |
| Профилирование | [`cargo-flamegraph`](https://github.com/flamegraph-rs/flamegraph) |
| Уроки модуля | [18.1 Измерение](01-measurement.md) · [18.2 Профилирование](02-profiling.md) · [18.3 Аллокации](03-fewer-allocations.md) |

## Задания для самостоятельного расширения

1. **Профилирование памяти.** Замерьте аллокации через `dhat` до и после оптимизации.
2. **Макрозамер.** Сравните версии `hyperfine` на файле из 100 000 строк.
3. **PGO.** Включите профильную оптимизацию и сравните скорость.
