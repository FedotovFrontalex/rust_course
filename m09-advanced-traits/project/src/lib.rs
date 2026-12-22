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
