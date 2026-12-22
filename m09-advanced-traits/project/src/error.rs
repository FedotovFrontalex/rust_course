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
