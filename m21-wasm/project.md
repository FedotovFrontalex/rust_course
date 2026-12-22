# Проект модуля 21. «Конвертер единиц»

**Модуль:** 21. WebAssembly · **Проект**  
**Предыдущий урок:** [21.8. WASI и серверный Wasm](08-wasi.md) · **Дальше:** [Экзамен по модулю 21](exam.md)

## Постановка

Браузерное приложение на Rust: конвертер единиц с интерфейсом на DOM. Чистая логика конвертации живёт в Rust и тестируется `cargo test`-ом без браузера; через границу — одна функция с числами и строками (уроки 21.1 и 21.4); DOM — минимальный клей на JS (урок 21.2).

```text
unit-converter
|-- Cargo.toml        crate-type: cdylib + rlib
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- units.rs      чистая логика: типы, ошибки, конвертация
|   `-- converter.rs  экспорты wasm-bindgen
|-- tests
|   `-- units_tests.rs  тесты логики без браузера
|-- index.html        страница конвертера
`-- main.js           клей: init и обработчик кнопки
```

Главная идея проекта: **разделение труда из урока 21.1.** Rust считает, JS показывает; через границу — одна функция, числа свободно, строки копией; ошибки — `Option` через границу (урок 21.3), а логика тестируется без браузера.

## Что понадобится

- Крейты: `wasm-bindgen` 0.2.
- Инструменты: `wasm-pack` (урок 21.2), локальный сервер для страницы.

## Как работать

Создайте крейт `cargo new unit-converter --lib`. Этапы: логика, экспорты, страница, клей, сборка.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "unit-converter"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
wasm-bindgen = "0.2"

[lints.clippy]
missing_errors_doc = "warn"
```

`crate-type` — обе формы: `cdylib` для wasm-pack, `rlib` для `cargo test`.

## Этап 2. Чистая логика

**Файл `src/units.rs`**

```rust
//! Чистая логика конвертации: без сети и DOM (урок 17.8).

#[derive(Debug, PartialEq)]
pub enum Unit {
    Celsius,
    Fahrenheit,
    Kilometer,
    Mile,
}

#[derive(Debug, PartialEq)]
pub enum ConvertError {
    UnknownUnit { name: String },
    IncompatibleUnits,
}

fn parse_unit(name: &str) -> Result<Unit, ConvertError> {
    match name {
        "celsius" => Ok(Unit::Celsius),
        "fahrenheit" => Ok(Unit::Fahrenheit),
        "km" => Ok(Unit::Kilometer),
        "mile" => Ok(Unit::Mile),
        _ => Err(ConvertError::UnknownUnit {
            name: String::from(name),
        }),
    }
}

/// Конвертация внутри одной системы единиц; разные семьи — ошибка.
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, ConvertError> {
    let from = parse_unit(from)?;
    let to = parse_unit(to)?;
    match (from, to) {
        (Unit::Celsius, Unit::Fahrenheit) => Ok(value * 1.8 + 32.0),
        (Unit::Fahrenheit, Unit::Celsius) => Ok((value - 32.0) / 1.8),
        (Unit::Kilometer, Unit::Mile) => Ok(value * 0.621_371),
        (Unit::Mile, Unit::Kilometer) => Ok(value / 0.621_371),
        _ => Err(ConvertError::IncompatibleUnits),
    }
}

/// Текст ошибки для пользователя — как `#[error("..")]` (урок 20.6).
pub fn error_text(error: &ConvertError) -> String {
    match error {
        ConvertError::UnknownUnit { name } => {
            format!("неизвестная единица: {name}")
        }
        ConvertError::IncompatibleUnits => String::from("единицы из разных систем"),
    }
}

#[cfg(test)]
#[path = "../tests/units_tests.rs"]
mod tests;
```

Конвертация — внутри одной семьи единиц; скрещивание температур с расстояниями — ошибка `IncompatibleUnits`, неизвестное имя — `UnknownUnit` с виновником внутри (урок 20.6).

## Этап 3. Экспорты

**Файл `src/converter.rs`**

```rust,ignore
//! Экспорты wasm-bindgen: числа и строки через границу (уроки 21.3 и 21.4).

use crate::units;
use wasm_bindgen::prelude::*;

/// Конвертация для JS: текст результата или `null` при ошибке
/// (Option через границу — урок 21.3).
#[wasm_bindgen]
pub fn convert_result(value: f64, from: &str, to: &str) -> Option<String> {
    units::convert(value, from, to).ok().map(|result| format!("{result:.4}"))
}
```

Одна функция через границу: `Option<String>` — число строкой или `null` (урок 21.3). Ошибки решает JS: «проверьте единицы».

## Этап 4. Корень

**Файл `src/lib.rs`**

```rust,ignore
//! Конвертер единиц: чистая логика и экспорты для браузера.

pub mod converter;
pub mod units;

pub use units::{convert, ConvertError, Unit};
```

## Этап 5. Тесты логики

**Файл `tests/units_tests.rs`**

```rust,ignore
//! Интеграционные тесты чистой логики конвертации.

use unit_converter::{convert, error_text, ConvertError};

#[test]
fn temperature_converts_both_ways() {
    let expected = (convert(100.0, "celsius", "fahrenheit").expect("тепло") - 212.0).abs();
    assert!(expected < 1e-9);
    let back = (convert(212.0, "fahrenheit", "celsius").expect("обратно") - 100.0).abs();
    assert!(back < 1e-9);
}

#[test]
fn distance_converts_kilometers_and_miles() {
    let miles = convert(10.0, "km", "mile").expect("мили");
    assert!((miles - 6.213_71).abs() < 1e-4);
    let km = convert(1.0, "mile", "km").expect("километры");
    assert!((km - 1.609_34).abs() < 1e-4);
}

#[test]
fn cross_family_is_an_error() {
    assert_eq!(
        convert(1.0, "celsius", "mile"),
        Err(ConvertError::IncompatibleUnits)
    );
}

#[test]
fn unknown_unit_names_the_culprit() {
    assert_eq!(
        convert(1.0, "лонна", "km"),
        Err(ConvertError::UnknownUnit {
            name: String::from("лонна"),
        })
    );
    assert_eq!(
        error_text(&ConvertError::UnknownUnit {
            name: String::from("лонна"),
        }),
        "неизвестная единица: лонна"
    );
}
```

## Этап 6. Страница и клей

**Файл `index.html`**

```html
<!DOCTYPE html>
<html>
  <body>
    <h1>Конвертер единиц</h1>
    <input id="value" type="number" step="any" placeholder="значение" />
    <input id="from" placeholder="из: celsius, fahrenheit, km, mile" />
    <input id="to" placeholder="в: celsius, fahrenheit, km, mile" />
    <button id="go">конвертировать</button>
    <p id="result"></p>
    <script type="module" src="main.js"></script>
  </body>
</html>
```

**Файл `main.js`**

```javascript
import init, { convert_result } from './pkg/unit_converter.js';

async function main() {
  await init();

  const convert = () => {
    const value = parseFloat(document.getElementById('value').value);
    const from = document.getElementById('from').value.trim();
    const to = document.getElementById('to').value.trim();
    const text = convert_result(value, from, to);
    document.getElementById('result').textContent =
      text === null ? 'ошибка: проверьте единицы' : text;
  };

  document.getElementById('go').addEventListener('click', convert);
}

main();
```

## Этап 7. Сборка и прогон

```console
$ cargo test
$ wasm-pack build --target web
$ npx serve .
$ # 100 celsius -> fahrenheit: 212.0000
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ wasm-pack build --target web
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Сборка и pkg/ | [урок 21.2 «Инструменты и первая сборка»](02-tools-first-build.md) |
| Граница типов | [урок 21.4 «Обмен данными»](04-data-exchange.md) |
| Связка с DOM | [урок 21.5 «Браузерное API»](05-browser-api.md) |

## Задания для самостоятельного расширения

1. **История конвертаций.** Добавьте хранение последних пяти конвертаций в `localStorage` (урок 21.5).
2. **Обратная кнопка.** Кнопка «поменять местами» меняет поля «из» и «в».
3. **Пакетный режим.** Экспорт `convert_batch(values: Box<[f64]>, from, to) -> Box<[f64]>` — одна граница для списка (урок 21.4).
