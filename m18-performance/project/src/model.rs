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
