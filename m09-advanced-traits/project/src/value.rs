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
