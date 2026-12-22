# Проект модуля 9. «Парсер настроек»

**Модуль:** 9. Продвинутые типажи, времена жизни и проектирование API · **Проект**  
**Предыдущий урок:** [9.7. Чтение сложных сигнатур](07-reading-signatures.md) · **Дальше:** [Экзамен по модулю 9](exam.md)

## Постановка

Почти каждой программе нужны настройки: адрес сервера, режим отладки, число повторов. Вы пишете библиотеку `settings`: она читает текст простого формата, находит параметры по имени и отдаёт их в нужном типе.

```text
# настройки сервиса
title = "локальный запуск"

[server]
port = 8080
host = localhost

[app]
debug = true
retries = 3
```

У библиотеки нет пользователя в терминале — её пользователь другой программист. Поэтому главное здесь не алгоритм (разбор занимает сто строк), а интерфейс: сигнатуры, ошибки, документация. Проект собирает приёмы всего модуля:

- времена жизни в результатах: `raw` возвращает `&Value`, заимствованный у `self` (урок 9.1);
- ассоциированный тип в ограничении: `T: TryFrom<&Value, Error = TypeError>` (урок 9.3);
- параметры `impl Into<Value>` и тип-результат по аннотации вызывающего (уроки 5.4 и 9.5);
- атрибуты `#[must_use]` и `#[non_exhaustive]` (урок 9.5);
- правило сироты в точной формулировке: реализации `TryFrom` для чужих типов `i64`, `bool`, `String` (урок 5.7 и ниже);
- документация с примерами и разделами `# Errors`, которую проверяют `cargo test` и `cargo clippy` (уроки 8.6 и 9.5).

Главная идея проекта: **библиотека ошибается громко, а используется тихо.** Каждая ошибка описана типом и снабжена номером строки, а правильное использование занимает одну строку: `let port: i64 = settings.get("server.port")?;`

## Что понадобится

Приёмы модуля и Модуля 5: `From` и `TryFrom`, реализация `Display` и `Error` для своих типов. Незнакомых приёма три:

- `BTreeMap` вместо `HashMap`: те же методы, но ключи всегда идут по алфавиту — порядок вывода предсказуем (обзор был в уроке 4.2);
- `entry(…).or_default()` — способ получить секцию, создав её, если секции ещё не было (урок 4.2);
- таблица `[lints.clippy]` в `Cargo.toml`: включает отдельные линты Clippy для пакета (урок 9.5).

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создаём библиотеку

```console
$ cd C:\projects
$ cargo new settings --lib
    Creating library package
```

Манифест дополнен таблицей линтов. Два линта из урока 9.5 теперь включены для всего пакета:

**Файл `Cargo.toml`**

```toml
[package]
name = "settings"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

`missing_errors_doc` следит, чтобы каждая открытая функция с `Result` описывала свои ошибки в разделе `# Errors`; `missing_panics_doc` — то же про `# Panics`. Оба по умолчанию выключены, поэтому их включают вручную.

Проект невелик, но разделён по смыслу — как в уроке 8.2:

```text
settings
|-- Cargo.toml
`-- src
    |-- lib.rs        корень крейта: Settings, реэкспорт и тесты
    |-- value.rs      значение и преобразования типов
    |-- error.rs      три ошибки
    `-- parser.rs     разбор текста
```

## Этап 2. Значения и преобразования

Значение параметра бывает трёх видов. Это перечисление и всё, что с ним умеют делать:

**Файл `src/value.rs`**

```rust,ignore
//! Значения параметров и их извлечение в нужный тип.

use crate::error::TypeError;

/// Одно значение: текст, целое число или логическое значение.
///
/// Атрибут `non_exhaustive` оставляет библиотеке право добавить новые виды
/// значений, не ломая `match` в чужом коде: там всё равно нужна ветка `_`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// Строка в кавычках или текст без кавычек.
    Text(String),
    /// Целое число.
    Number(i64),
    /// `true` или `false`.
    Flag(bool),
}

impl Value {
    /// Название вида значения — для сообщений об ошибках.
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Value::Text(_) => "текст",
            Value::Number(_) => "число",
            Value::Flag(_) => "логическое значение",
        }
    }
}

/// Текстовый параметр.
impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Value::Text(String::from(text))
    }
}

/// Текстовый параметр.
impl From<String> for Value {
    fn from(text: String) -> Self {
        Value::Text(text)
    }
}

/// Числовой параметр.
impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Value::Number(number)
    }
}

/// Логический параметр.
impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Value::Flag(flag)
    }
}

// Ниже — извлечение значений. Правило сироты разрешает такие реализации:
// типаж `TryFrom` чужой, тип результата тоже чужой, но среди аргументов
// типажа есть местный — `&Value`.

/// Целое число.
impl TryFrom<&Value> for i64 {
    type Error = TypeError;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        match value {
            Value::Number(number) => Ok(*number),
            other => Err(TypeError::new("целое число", other)),
        }
    }
}

/// Логическое значение.
impl TryFrom<&Value> for bool {
    type Error = TypeError;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        match value {
            Value::Flag(flag) => Ok(*flag),
            other => Err(TypeError::new("логическое значение", other)),
        }
    }
}

/// Текст: копия строки.
impl TryFrom<&Value> for String {
    type Error = TypeError;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        match value {
            Value::Text(text) => Ok(text.clone()),
            other => Err(TypeError::new("текст", other)),
        }
    }
}
```

- `Value` помечен `non_exhaustive`. Если позже появится вид «список», чужой `match` с веткой `_` останется рабочим.
- Четыре реализации `From` дают параметру `set` тип `impl Into<Value>`: вызывающий передаёт `9000_i64`, `true` или строку и не строит `Value` вручную.
- Три реализации `TryFrom<&Value>` — основа типизированного доступа. Ассоциированный тип `Error` у всех один, `TypeError`: поэтому в ограничении можно написать `Error = TypeError`.
- `kind()` — внутренний помощник: название вида для сообщений об ошибках.

> **Правило сироты — точно.** `TryFrom` чужой, `i64` тоже чужой. Реализация разрешена, потому что среди аргументов типажа есть местный тип — `&Value`. Формулировка урока 5.7 была краткой; полная — в Справочнике, ссылка в конце проекта.

## Этап 3. Ошибки

Три ошибки — три разных вопроса: «что не так с текстом», «что не так с типом», «почему параметр не получен». У каждой свой тип, своё сообщение и свой набор сведений:

**Файл `src/error.rs`**

```rust,ignore
//! Ошибки библиотеки: разбор текста и доступ к параметрам.

use std::error::Error;
use std::fmt;

use crate::value::Value;

/// Что именно не так со строкой файла.
///
/// Перечисление закрыто атрибутом `non_exhaustive`: новые причины можно
/// добавлять, не ломая чужие `match`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseKind {
    /// Строка не похожа ни на комментарий, ни на заголовок, ни на «ключ = значение».
    MissingEquals,
    /// Открывающая кавычка без закрывающей.
    UnclosedQuote,
    /// Число не помещается в диапазон `i64`.
    BadNumber,
    /// Имя секции пусто или содержит недопустимые символы.
    BadSectionHeader,
    /// Ключ пуст или содержит недопустимые символы.
    BadKey,
    /// Ключ в одной секции повторяется.
    DuplicateKey {
        /// Имя повторившегося ключа.
        key: String,
    },
    /// Секция с таким именем уже была.
    DuplicateSection {
        /// Имя повторившейся секции.
        name: String,
    },
}

impl ParseKind {
    /// Описание причины для сообщения об ошибке.
    fn describe(&self) -> String {
        match self {
            ParseKind::MissingEquals => String::from("ожидалась строка «ключ = значение»"),
            ParseKind::UnclosedQuote => String::from("не закрыта кавычка"),
            ParseKind::BadNumber => String::from("число не помещается в диапазон i64"),
            ParseKind::BadSectionHeader => String::from("некорректный заголовок секции"),
            ParseKind::BadKey => String::from("некорректное имя ключа"),
            ParseKind::DuplicateKey { key } => format!("ключ «{key}» повторяется"),
            ParseKind::DuplicateSection { name } => format!("секция «{name}» повторяется"),
        }
    }
}

/// Ошибка разбора: номер строки и причина.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    line: usize,
    kind: ParseKind,
}

impl ParseError {
    /// Собирает ошибку для строки с данным номером.
    pub(crate) fn new(line: usize, kind: ParseKind) -> Self {
        ParseError { line, kind }
    }

    /// Номер строки, начиная с единицы.
    pub fn line(&self) -> usize {
        self.line
    }

    /// Причина ошибки.
    pub fn kind(&self) -> &ParseKind {
        &self.kind
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "строка {}: {}", self.line, self.kind.describe())
    }
}

impl Error for ParseError {}

/// Значение найдено, но другого типа.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError {
    expected: &'static str,
    found: &'static str,
}

impl TypeError {
    /// Запоминает, что ожидалось и что оказалось.
    pub(crate) fn new(expected: &'static str, value: &Value) -> Self {
        TypeError {
            expected,
            found: value.kind(),
        }
    }

    /// Какой тип ожидался.
    pub fn expected(&self) -> &'static str {
        self.expected
    }

    /// Какой тип найден.
    pub fn found(&self) -> &'static str {
        self.found
    }
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ожидалось: {}; найдено: {}", self.expected, self.found)
    }
}

impl Error for TypeError {}

/// Обращение к параметру не удалось.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LookupError {
    /// В имени больше одной точки или есть недопустимые символы.
    InvalidKey {
        /// Имя, которое не прошло проверку.
        key: String,
    },
    /// Параметра с таким именем нет.
    Missing {
        /// Имя, которое искали.
        key: String,
    },
    /// Параметр есть, но значение другого типа.
    WrongType(TypeError),
}

impl fmt::Display for LookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LookupError::InvalidKey { key } => write!(f, "некорректное имя ключа «{key}»"),
            LookupError::Missing { key } => write!(f, "параметр «{key}» не найден"),
            LookupError::WrongType(error) => write!(f, "неверный тип: {error}"),
        }
    }
}

impl LookupError {
    /// Имя не прошло проверку.
    pub(crate) fn invalid_key(key: &str) -> Self {
        LookupError::InvalidKey {
            key: String::from(key),
        }
    }

    /// Параметра с таким именем нет.
    pub(crate) fn missing(key: &str) -> Self {
        LookupError::Missing {
            key: String::from(key),
        }
    }
}

impl Error for LookupError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LookupError::WrongType(error) => Some(error),
            _ => None,
        }
    }
}
```

- `ParseKind` перечисляет причины отказа и закрыт `non_exhaustive`. `ParseError` добавляет к причине номер строки: пользователь файла сразу видит, куда смотреть.
- `TypeError` запоминает, какой тип ожидался и какой найден.
- `LookupError` объединяет три исхода обращения: некорректное имя, отсутствие параметра, другой тип значения. Метод `source` показывает исходную `TypeError` — цепочка ошибок из урока 5.6.

## Этап 4. Разбор текста

Разбор идёт по строкам и останавливается на первой ошибке. Состояние одно — имя текущей секции:

**Файл `src/parser.rs`**

```rust,ignore
//! Разбор текста настроек: построчный проход с проверками.

use std::collections::BTreeMap;

use crate::error::{LookupError, ParseError, ParseKind};
use crate::value::Value;
use crate::Settings;

/// Годится ли строка как имя секции или ключа: не пуста и состоит из букв,
/// цифр, `_` и `-`.
pub(crate) fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_alphanumeric() || character == '_' || character == '-')
}

/// Делит полное имя на секцию и ключ. У корневых параметров секция пуста.
pub(crate) fn split_key(key: &str) -> Result<(&str, &str), LookupError> {
    let (section, name) = key.split_once('.').unwrap_or(("", key));
    let valid = is_valid_name(name) && (section.is_empty() || is_valid_name(section));
    if valid {
        Ok((section, name))
    } else {
        Err(LookupError::invalid_key(key))
    }
}

/// Разбирает текст в настройки. Первая ошибка останавливает разбор.
pub(crate) fn parse(text: &str) -> Result<Settings, ParseError> {
    let mut settings = Settings::default();
    let mut section = String::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let name = parse_header(line)
                .map_err(|kind| ParseError::new(number, kind))?;
            if settings.sections.contains_key(&name) {
                let kind = ParseKind::DuplicateSection { name: name.clone() };
                return Err(ParseError::new(number, kind));
            }
            settings.sections.insert(name.clone(), BTreeMap::new());
            section = name;
        } else {
            let (key, value) = parse_entry(line, number)?;
            let entries = settings.sections.entry(section.clone()).or_default();
            if entries.insert(key.clone(), value).is_some() {
                return Err(ParseError::new(number, ParseKind::DuplicateKey { key }));
            }
        }
    }
    Ok(settings)
}

/// Выделяет имя секции из строки вида `[server]`.
fn parse_header(line: &str) -> Result<String, ParseKind> {
    if !line.ends_with(']') {
        return Err(ParseKind::BadSectionHeader);
    }
    let name = line[1..line.len() - 1].trim();
    if is_valid_name(name) {
        Ok(String::from(name))
    } else {
        Err(ParseKind::BadSectionHeader)
    }
}

/// Разбирает строку «ключ = значение».
fn parse_entry(line: &str, number: usize) -> Result<(String, Value), ParseError> {
    let (name, text) = match line.split_once('=') {
        Some((name, text)) => (name.trim(), text.trim()),
        None => return Err(ParseError::new(number, ParseKind::MissingEquals)),
    };
    if !is_valid_name(name) {
        return Err(ParseError::new(number, ParseKind::BadKey));
    }
    let value = parse_value(text, number)?;
    Ok((String::from(name), value))
}

/// Определяет тип значения по его записи.
fn parse_value(text: &str, number: usize) -> Result<Value, ParseError> {
    if text.starts_with('"') {
        if text.len() >= 2 && text.ends_with('"') {
            return Ok(Value::Text(String::from(&text[1..text.len() - 1])));
        }
        return Err(ParseError::new(number, ParseKind::UnclosedQuote));
    }
    match text {
        "true" => Ok(Value::Flag(true)),
        "false" => Ok(Value::Flag(false)),
        _ if looks_like_number(text) => text
            .parse::<i64>()
            .map(Value::Number)
            .map_err(|_| ParseError::new(number, ParseKind::BadNumber)),
        _ => Ok(Value::Text(String::from(text))),
    }
}

/// Похож ли текст на целое число: необязательный минус и только цифры.
fn looks_like_number(text: &str) -> bool {
    let digits = if text.starts_with('-') { &text[1..] } else { text };
    !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
}
```

- Пустые строки и комментарии пропускаются.
- Строка в квадратных скобках — заголовок: имя проверяется `is_valid_name`, повтор заголовка — ошибка.
- Остальное должно быть записью «ключ = значение». Запись попадает в текущую секцию через `entry(…).or_default()`, поэтому корневые параметры работают без специального случая: корень — это секция с пустым именем.
- Значение разбирает `parse_value`: кавычки — текст, `true` и `false` — логическое значение, минус с цифрами — число, всё остальное — текст без кавычек.
- Имена секций и ключей допускают только буквы, цифры, `_` и `-`. Благодаря этому точка в полном имени всегда разделяет секцию и ключ: `split_key` делит по первой точке и проверяет обе части.

## Этап 5. Интерфейс библиотеки

Всё, что видит пользователь, лежит в корне крейта. Три внутренних модуля закрыты, нужные типы реэкспортированы:

**Файл `src/lib.rs`**

```rust,ignore
//! Чтение файлов настроек простого формата.
//!
//! Формат — текст из трёх видов строк: заголовок секции в квадратных скобках,
//! строка «ключ = значение» и комментарий от `#` до конца строки. Пустые
//! строки не учитываются. Параметры до первого заголовка лежат в корне.
//!
//! Наружу показаны типы из корня крейта: `Settings`, `Value` и три ошибки.
//! Внутренние модули закрыты.
//!
//! # Examples
//!
//!     use settings::Settings;
//!     # fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let text = "[server]\nport = 8080\nhost = localhost\n";
//!     let settings = Settings::parse(text)?;
//!     let port: i64 = settings.get("server.port")?;
//!     assert_eq!(port, 8080);
//!     # Ok(())
//!     # }

mod error;
mod parser;
mod value;

use std::collections::BTreeMap;

pub use error::{LookupError, ParseError, ParseKind, TypeError};
pub use value::Value;

/// Настройки, разбитые на секции.
///
/// Параметры до первого заголовка лежат в корневой секции с пустым именем.
/// Секции и ключи внутри них хранятся в алфавитном порядке.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    sections: BTreeMap<String, BTreeMap<String, Value>>,
}

impl Default for Settings {
    /// Пустые настройки: только корневая секция.
    fn default() -> Self {
        let mut sections = BTreeMap::new();
        sections.insert(String::new(), BTreeMap::new());
        Settings { sections }
    }
}

impl Settings {
    /// Разбирает текст в формате настроек.
    ///
    /// Разбор строгий: повторяющиеся секции и ключи, строки без знака
    /// равенства и незакрытые кавычки считаются ошибками.
    ///
    /// # Examples
    ///
    ///     use settings::Settings;
    ///     # fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let settings = Settings::parse("port = 8080")?;
    ///     let port: i64 = settings.get("port")?;
    ///     assert_eq!(port, 8080);
    ///     # Ok(())
    ///     # }
    ///
    /// # Errors
    ///
    /// Возвращает [`ParseError`] с номером первой строки, которая не соответствует формату.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        parser::parse(text)
    }

    /// Значение параметра без преобразования типа.
    ///
    /// # Errors
    ///
    /// Возвращает [`LookupError::InvalidKey`], если имя некорректно,
    /// и [`LookupError::Missing`], если параметра нет.
    pub fn raw(&self, key: &str) -> Result<&Value, LookupError> {
        let (section, name) = parser::split_key(key)?;
        let found = self
            .sections
            .get(section)
            .and_then(|entries| entries.get(name));
        found.ok_or_else(|| LookupError::missing(key))
    }

    /// Значение параметра в заданном типе.
    ///
    /// Тип задают аннотацией или Turbofish. Годятся `i64`, `bool` и `String`.
    ///
    /// # Examples
    ///
    ///     use settings::Settings;
    ///     # fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let settings = Settings::parse("[app]\ndebug = true\n")?;
    ///     let debug: bool = settings.get("app.debug")?;
    ///     assert!(debug);
    ///     # Ok(())
    ///     # }
    ///
    /// # Errors
    ///
    /// Ошибка та же, что у [`Settings::raw`], или [`LookupError::WrongType`],
    /// если параметр есть, но другого типа.
    pub fn get<T: TryFrom<&Value, Error = TypeError>>(&self, key: &str) -> Result<T, LookupError> {
        T::try_from(self.raw(key)?)
            .map_err(LookupError::WrongType)
    }

    /// Записывает или заменяет параметр.
    ///
    /// # Examples
    ///
    ///     use settings::Settings;
    ///     # fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut settings = Settings::default();
    ///     settings.set("server.port", 9000_i64)?;
    ///     assert_eq!(settings.get::<i64>("server.port")?, 9000);
    ///     # Ok(())
    ///     # }
    ///
    /// # Errors
    ///
    /// Возвращает [`LookupError::InvalidKey`], если имя некорректно.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) -> Result<(), LookupError> {
        let (section, name) = parser::split_key(key)?;
        let entries = self.sections.entry(String::from(section)).or_default();
        entries.insert(String::from(name), value.into());
        Ok(())
    }

    /// Записывает настройки в текст того же формата.
    ///
    /// Корневые параметры идут первыми, секции — по алфавиту. Текст всегда
    /// берётся в кавычки, поэтому результат снова разбираётся [`Settings::parse`].
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (name, entries) in &self.sections {
            if !name.is_empty() {
                text.push_str(&format!("[{name}]\n"));
            }
            for (key, value) in entries {
                let rendered = render(value);
                text.push_str(&format!("{key} = {rendered}\n"));
            }
            if !entries.is_empty() {
                text.push('\n');
            }
        }
        text
    }

    /// Имена секций в алфавитном порядке, без корневой.
    pub fn section_names(&self) -> impl Iterator<Item = &str> {
        self.sections
            .keys()
            .filter(|name| !name.is_empty())
            .map(String::as_str)
    }

    /// Параметры одной секции: пары «ключ, значение» в алфавитном порядке.
    ///
    /// Для корневых параметров имя секции — пустая строка.
    pub fn entries(&self, section: &str) -> Option<impl Iterator<Item = (&str, &Value)>> {
        let entries = self.sections.get(section)?;
        Some(entries.iter().map(|(key, value)| (key.as_str(), value)))
    }
}

/// Записывает значение так, чтобы оно снова разобралось.
fn render(value: &Value) -> String {
    match value {
        Value::Text(inner) => format!("\"{inner}\""),
        Value::Number(number) => number.to_string(),
        Value::Flag(flag) => flag.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Образец текста настроек.
    fn sample() -> Settings {
        let mut text = String::from("title = \"демонстрация\"\n\n[server]\n");
        text.push_str("port = 8080\nhost = localhost\n\n[app]\n");
        text.push_str("debug = true\nretries = 3\n");
        Settings::parse(&text).expect("образец должен разбираться")
    }

    #[test]
    fn reads_root_and_sections() {
        let settings = sample();
        assert_eq!(settings.get::<i64>("server.port"), Ok(8080));
        assert_eq!(settings.get("title"), Ok(String::from("демонстрация")));
        assert_eq!(settings.get::<bool>("app.debug"), Ok(true));
        let host = Value::Text(String::from("localhost"));
        assert_eq!(settings.raw("server.host"), Ok(&host));
    }

    #[test]
    fn reports_the_first_bad_line() {
        let error = Settings::parse("port 8080").expect_err("нет знака равенства");
        assert_eq!(error.line(), 1);
        assert_eq!(error.kind(), &ParseKind::MissingEquals);

        let text = "[server]\nport = 1\nport = 2\n";
        let error = Settings::parse(text).expect_err("ключ повторяется");
        assert_eq!(error.line(), 3);
        assert_eq!(error.to_string(), "строка 3: ключ «port» повторяется");
    }

    #[test]
    fn rejects_bad_values_and_headers() {
        let text = "[server]\nname = \"открыта\n";
        let error = Settings::parse(text).expect_err("нет закрывающей кавычки");
        assert_eq!(error.kind(), &ParseKind::UnclosedQuote);
        let error = Settings::parse("[]\n").expect_err("пустое имя секции");
        assert_eq!(error.kind(), &ParseKind::BadSectionHeader);
        let error = Settings::parse("n = 99999999999999999999\n").expect_err("число не помещается");
        assert_eq!(error.kind(), &ParseKind::BadNumber);
        let error = Settings::parse("[a]\n[a]\n").expect_err("секция повторяется");
        let kind = ParseKind::DuplicateSection {
            name: String::from("a"),
        };
        assert_eq!(error.kind(), &kind);
    }

    #[test]
    fn lookup_errors_are_specific() {
        let settings = sample();
        let missing = LookupError::Missing {
            key: String::from("app.missing"),
        };
        assert_eq!(settings.get::<i64>("app.missing"), Err(missing));
        let invalid = LookupError::InvalidKey {
            key: String::from("a.b.c"),
        };
        assert_eq!(settings.get::<i64>("a.b.c"), Err(invalid));
        let error = settings.get::<i64>("server.host").expect_err("это текст, а не число");
        assert!(matches!(error, LookupError::WrongType(_)));
    }

    #[test]
    fn set_and_write_round_trip() {
        let mut settings = sample();
        settings.set("server.port", 9000_i64).expect("ключ корректен");
        settings.set("app.log_path", "/var/log/app").expect("ключ корректен");
        let again = Settings::parse(&settings.to_text()).expect("запись читается обратно");
        assert_eq!(again, settings);
    }

    #[test]
    fn lists_sections_and_entries() {
        let settings = sample();
        let names: Vec<&str> = settings.section_names().collect();
        assert_eq!(names, ["app", "server"]);
        let mut server = settings.entries("server").expect("секция есть");
        let host = Value::Text(String::from("localhost"));
        assert_eq!(server.next(), Some(("host", &host)));
        assert_eq!(server.next(), Some(("port", &Value::Number(8080))));
        assert_eq!(server.next(), None);
        assert!(settings.entries("нет такой секции").is_none());
    }
}
```

Решения по интерфейсу — по порядку:

- **Документация — часть кода.** Четыре примера в комментариях `///` и `//!` компилируются и запускаются как тесты. У функций с `Result` есть раздел `# Errors` — того требуют включённые линты.
- **`Default` создаёт корневую секцию.** Пустые настройки и настройки только с корневыми параметрами не требуют особой обработки.
- **Времена жизни не написаны ни разу.** `raw(&self) -> Result<&Value, LookupError>` обходится выводом: результат заимствован у `self`, и запись с явным `'a` ничего не добавила бы (урок 9.1).
- **`get` — типизированный доступ.** Ограничение `T: TryFrom<&Value, Error = TypeError>` говорит: «любой тип, который умеет получаться из значения». Тип `T` называет вызывающий — аннотацией `let port: i64 = …` или Turbofish `get::<bool>(…)` (урок 9.7).
- **`set` принимает `impl Into<Value>`.** Запись значения не громче чтения.
- **`to_text` помечен `#[must_use]`.** Результат единственный смысл вызова; проигнорированная строка — почти всегда ошибка.
- **`entries` возвращает итератор.** Пользователь перебирает параметры, не получая доступа к внутреннему `BTreeMap`.
- **Тесты описывают правила.** Шесть тестов: чтение корня и секций, первая плохая строка, отказы разбора, ошибки обращения, запись с повторным чтением, перечисление секций.

## Этап 6. Проверка изнутри и снаружи

Команды выполняются из папки проекта.

```console
$ cargo fmt
$ cargo clippy --all-targets -- -D warnings
$ cargo test
   Compiling settings v0.1.0 (C:\projects\settings)
    Finished `test` profile [unoptimized] target(s) directory in 1.20s
     Running unittests src/lib.rs

test lists_sections_and_entries ... ok
test lookup_errors_are_specific ... ok
test reads_root_and_sections ... ok
test rejects_bad_values_and_headers ... ok
test reports_the_first_bad_line ... ok
test set_and_write_round_trip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests settings

running 4 tests

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
```

Вывод приведён в сокращённом виде: служебные строки и имена doc-тестов могут отличаться. Главное — две строки `test result: ok`: шесть модульных тестов и четыре примера из документации.

Взгляд пользователя — короткая программа, которая подключает библиотеку:

```rust,ignore
use settings::Settings;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("settings.conf")?;
    let settings = Settings::parse(&text)?;
    let port: i64 = settings.get("server.port")?;
    println!("порт сервиса: {port}");
    Ok(())
}
```

Ни одного `unwrap`, ни одной проверки флага: всё, что может пойти не так, выражено через `Result`. Сайт документации собирается командой из урока 8.6:

```console
$ cargo doc --no-deps
 Documenting settings v0.1.0 (C:\projects\settings)
    Finished `dev` profile [unoptimized + debuginfo] target(s) directory in 2.05s
     Generated C:\projects\settings\target\doc\settings\index.html
```

## Финальная проверка

```console
$ cargo fmt
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo doc --no-deps
```

Проект засчитан, если тесты проходят, замечаний нет, а вывод совпадает с приведённым на этапе 6. Проверьте руками:

- граница крейта: добавьте в другую программу строку `use settings::parser;` — ошибка E0603, модуль закрыт;
- `non_exhaustive`: в чужой программе разберите `Value` оператором `match` без ветки `_` — ошибка E0004;
- документация: удалите раздел `# Errors` у `Settings::parse` и выполните `cargo clippy` — предупреждение `missing_errors_doc`;
- имена: вызов `settings.set("a.b.c", 1)` возвращает `LookupError::InvalidKey`;
- примеры: четыре doc-теста запускаются вместе с модульными.

## Справочная реализация

Готовый проект — в папке `project/`: четыре файла исходников, около шестисот пятидесяти строк вместе с документацией и тестами. Прочитайте тесты в `lib.rs`: они описывают правила, о которых шла речь на этапах, и пригодятся в Модуле 10, где эту библиотеку ждёт полное покрытие и бенчмарки.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Правила хорошего интерфейса | [Rust API Guidelines: чек-лист](https://rust-lang.github.io/api-guidelines/checklist.html) · [документация](https://rust-lang.github.io/api-guidelines/documentation.html) · [безопасность типов](https://rust-lang.github.io/api-guidelines/type-safety.html) · [развитие без поломок](https://rust-lang.github.io/api-guidelines/future-proofing.html) |
| Комментарии `///` и doc-тесты | [Книга rustdoc](https://doc.rust-lang.org/rustdoc/index.html) |
| Правило сироты | [Справочник: реализации](https://doc.rust-lang.org/reference/items/implementations.html) · [E0117](https://doc.rust-lang.org/error_codes/E0117.html) |
| Типы проекта | [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) · [`Error`](https://doc.rust-lang.org/std/error/trait.Error.html) |
| Команды проекта | [`cargo doc`](https://doc.rust-lang.org/cargo/commands/cargo-doc.html) · [`cargo test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html) · [`cargo clippy`](https://doc.rust-lang.org/cargo/commands/cargo-clippy.html) · [`cargo fmt`](https://doc.rust-lang.org/cargo/commands/cargo-fmt.html) |
| Настройка линтов | [Справочник Cargo: таблица `lints`](https://doc.rust-lang.org/cargo/reference/lints.html) |
| Ошибки проекта | [E0004](https://doc.rust-lang.org/error_codes/E0004.html) · [E0603](https://doc.rust-lang.org/error_codes/E0603.html) |

## Задания для самостоятельного расширения

1. **Тип для порта.** Добавьте newtype `Port(u16)` с проверкой диапазона и реализуйте `TryFrom<&Value>` для него. Подсказка: сначала `i64`, затем проверка границ — как `Age` из урока 5.4.
2. **Построитель.** Напишите потребляющий построитель для программной сборки настроек: `Settings::builder().set("server.port", 80)?.set("app.debug", true)?.build()`. Подсказка: урок 9.6.
3. **Типизированные ключи.** Опишите известные ключи типами-маркерами: `struct ServerPort;` с ассоциированной константой `NAME` и типом значения, а метод `fetch` пусть возвращает значение нужного типа. Подсказка: `PhantomData` и ассоциированные типы из уроков 9.3 и 9.4.
4. **Списки.** Добавьте вид значения «список»: `ports = [80, 443, 8080]`. Понадобятся вариант `Value::List` и разбор содержимого скобок. Подсказка: `non_exhaustive` на `Value` уже подготовил пользователей к новому варианту.
5. **Подключение файлов.** Строка `include = "logging.conf"` должна вставлять на своё место содержимое другого файла. Напишите `Settings::load(path)`, которая читает файл и обрабатывает подключения. Подсказка: `fs::read_to_string` и рекурсивный вызов.
