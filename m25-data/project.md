# Проект модуля 25. «ETL-инструмент»

**Модуль:** 25. Обработка данных · **Проект**  
**Предыдущий урок:** [25.7. Экспорт и отчёты](07-export-reports.md) · **Дальше:** [Экзамен по модулю 25](exam.md)

## Постановка

ETL-инструмент командной строки: читает CSV-файл разнородных строк, фильтрует взрослых, сортирует по возрасту, печатает отчёт. Всё — без зависимостей: парсер CSV, фильтр и сортировка, отчёт с табуляцией (уроки 25.2, 25.3 и 25.7).

```text
etl-tool
|-- Cargo.toml
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- extract.rs    разбор CSV: строки и ошибки (уроки 25.3 и 4.6)
|   |-- transform.rs  фильтр и сортировка (уроки 25.2 и 18.4)
|   `-- report.rs     строка отчёта (урок 25.7)
`-- tests
    |-- extract_tests.rs     тесты разбора
    |-- transform_tests.rs   тесты преобразования
    `-- report_tests.rs      тесты отчёта
```

Главная идея проекта: **ETL — три чистые стадии.** Извлечение, преобразование и отчёт — отдельные модули с тестами; вся логика тестируется на ПК без реальных файлов (уроки 17.8 и 24.1).

## Что понадобится

- Крейты: только стандартная библиотека.
- Все стадии тестируются `cargo test`-ом (уроки 17.8).

## Как работать

Создайте крейт `cargo new etl-tool --lib`. Этапы: извлечение, преобразование, отчёт, тесты.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "etl-tool"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Извлечение

**Файл `src/extract.rs`**

```rust
//! Извлечение: парсер CSV-строк без зависимостей (уроки 25.3 и 23.2).

#[derive(Debug, PartialEq)]
pub struct CsvRow {
    pub name: String,
    pub age: u32,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    BadFieldCount,
    BadAge,
}

/// Разбор CSV-строки: «имя,возраст» → `CsvRow`.
pub fn parse_csv(line: &str) -> Result<CsvRow, ParseError> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 2 {
        return Err(ParseError::BadFieldCount);
    }
    let age = parts[1]
        .trim()
        .parse::<u32>()
        .map_err(|_| ParseError::BadAge)?;
    Ok(CsvRow {
        name: parts[0].trim().to_string(),
        age,
    })
}

/// Разбор всего файла: строки через `\n`, заголовок пропускается.
pub fn parse_csv_lines(text: &str) -> Result<Vec<CsvRow>, ParseError> {
    let mut rows = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if index == 0 || line.trim().is_empty() {
            continue; // заголовок и пустые строки
        }
        rows.push(parse_csv(line)?);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "../tests/extract_tests.rs"]
mod tests;
```

Разбор строки — две колонки: имя и возраст; ошибки — `BadFieldCount` и `BadAge` (уроки 4.6 и 20.6). Заголовок и пустые строки пропускаются.

## Этап 3. Преобразование

**Файл `src/transform.rs`**

```rust,ignore
//! Преобразование: фильтр и сортировка строк (уроки 25.2 и 18.4).

use crate::extract::CsvRow;

/// Фильтр: взрослые (возраст ≥ порога).
pub fn filter_rows(rows: &[CsvRow], min_age: u32) -> Vec<CsvRow> {
    rows.iter()
        .filter(|row| row.age >= min_age)
        .cloned()
        .collect()
}

/// Сортировка по возрастанию возраста.
pub fn sort_rows(rows: &mut Vec<CsvRow>) {
    rows.sort_by_key(|row| row.age);
}

#[cfg(test)]
#[path = "../tests/transform_tests.rs"]
mod tests;
```

Фильтр взрослых (возраст ≥ порога) и сортировка по возрасту — выражения из урока 25.2 в чистых функциях.

## Этап 4. Отчёт

**Файл `src/report.rs`**

```rust
//! Отчёт: строка загрузки с форматированием (уроки 25.7 и 25.2).

/// Строка отчёта: имя и возраст с табуляцией.
pub fn report_line(name: &str, age: u32) -> String {
    format!("{name}\t{age}")
}

#[cfg(test)]
#[path = "../tests/report_tests.rs"]
mod tests;
```

Строка отчёта с табуляцией — формат для импорта в XLSX (уроки 25.7 и 4.3).


## Этап 5. Корень

**Файл `src/lib.rs`**

```rust,ignore
//! ETL-инструмент: чтение CSV, преобразование, запись JSON.

pub mod extract;
pub mod report;
pub mod transform;

pub use extract::{parse_csv, CsvRow};
pub use report::report_line;
pub use transform::{filter_rows, sort_rows};
```

## Этап 6. Тесты

**Файл `tests/extract_tests.rs`**

```rust,ignore
//! Тесты извлечения.

use etl_tool::{parse_csv, parse_csv_lines, CsvRow, ParseError};

#[test]
fn parse_csv_row() {
    let row = parse_csv("Анна,25").expect("строка");
    assert_eq!(row, CsvRow { name: String::from("Анна"), age: 25 });
}

#[test]
fn parse_csv_rejects_bad_rows() {
    assert_eq!(parse_csv("только имя"), Err(ParseError::BadFieldCount));
    assert_eq!(parse_csv("Анна,не возраст"), Err(ParseError::BadAge));
}

#[test]
fn parse_csv_lines_skips_header() {
    let text = "name,age\nАнна,25\nБорис,31\n";
    let rows = parse_csv_lines(text).expect("разбор");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].name, "Борис");
}

#[test]
fn parse_csv_lines_rejects_bad_line() {
    assert_eq!(
        parse_csv_lines("name,age\nбез возраста"),
        Err(ParseError::BadFieldCount)
    );
}
```

**Файл `tests/transform_tests.rs`**

```rust,ignore
//! Тесты преобразования.

use etl_tool::{filter_rows, sort_rows, CsvRow};

fn row(name: &str, age: u32) -> CsvRow {
    CsvRow {
        name: String::from(name),
        age,
    }
}

#[test]
fn filter_keeps_adults() {
    let rows = [row("дети", 10), row("взрослый", 25)];
    assert_eq!(filter_rows(&rows, 18), vec![row("взрослый", 25)]);
    assert!(filter_rows(&rows, 100).is_empty());
}

#[test]
fn sort_orders_by_age() {
    let mut rows = vec![row("старший", 40), row("младший", 18)];
    sort_rows(&mut rows);
    assert_eq!(rows[0].name, "младший");
    assert_eq!(rows[1].name, "старший");
}
```

**Файл `tests/report_tests.rs`**

```rust,ignore
//! Тесты отчёта.

use etl_tool::report_line;

#[test]
fn report_line_formats_row() {
    assert_eq!(report_line("Анна", 25), "Анна\t25");
}

#[test]
fn report_line_uses_tabs() {
    let line = report_line("Борис", 31);
    assert!(line.contains('\t'));
}
```

## Этап 7. Прогон

```console
$ cargo test
running 10 tests
...
test result: ok. 10 passed
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Форматы | [урок 25.3 «Форматы данных»](03-formats.md) |
| Агрегаты | [урок 25.2 «Polars»](02-polars.md) |
| Отчёты | [урок 25.7 «Экспорт и отчёты»](07-export-reports.md) |
| Разделение логики | [урок 17.8 «Тестирование сервиса»](../m17-backend/08-testing.md) |

## Задания для самостоятельного расширения

1. **JSON-выход.** Сериализуйте результат в JSON без serde — строки формата из урока 21.4.
2. **Polars-версия.** Перепишите ETL на LazyFrame с проекцией и sink (уроки 25.2 и 25.4).
3. **XLSX-отчёт.** Замените табуляцию на rust_xlsxwriter (уроки 25.7 и 24.8).
