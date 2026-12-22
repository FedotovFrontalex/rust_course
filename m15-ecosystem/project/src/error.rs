//! Ошибка библиотеки: одна на все случаи, с понятным текстом.

use std::error::Error as StdError;
use std::fmt;
use std::io;

/// Результат работы библиотеки.
pub type Result<T> = std::result::Result<T, Error>;

/// Правило имени для входа — для сообщения об ошибке.
const LOGIN_RULE: &str = "3–32 символа, первый — буква или цифра, дальше буквы, цифры, `_` и `-`";

/// Что помешало выполнить команду.
#[derive(Debug)]
pub enum Error {
    /// Настройки не разобрались или содержат недопустимые значения.
    Config(String),
    /// Имя для входа не подходит под правило.
    InvalidLogin(String),
    /// Записи с таким именем нет.
    UnknownLogin(String),
    /// Запись с таким именем уже есть.
    LoginTaken(String),
    /// Пароль короче минимума из настроек.
    WeakPassword(usize),
    /// Пароль не задан: нет переменной окружения и ввод пуст.
    PasswordMissing,
    /// Не удалось прочитать или записать файл.
    Io(io::Error),
    /// Файл с записями повреждён.
    Json(serde_json::Error),
    /// Генератор операционной системы отказал.
    Random(getrandom::Error),
    /// Сбой при хешировании или проверке пароля.
    Hash(argon2::password_hash::Error),
    /// Сбой при выпуске или проверке токена.
    Token(jsonwebtoken::errors::Error),
    /// Секрет подписи слишком короткий или его не удалось создать.
    Secret(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(message) => write!(f, "настройки: {message}"),
            Self::InvalidLogin(login) => write!(f, "имя «{login}» не подходит: {LOGIN_RULE}"),
            Self::UnknownLogin(login) => write!(f, "записи «{login}» нет"),
            Self::LoginTaken(login) => write!(f, "запись «{login}» уже есть"),
            Self::WeakPassword(minimum) => write!(f, "пароль короче {minimum} символов"),
            Self::PasswordMissing => write!(f, "пароль не задан"),
            Self::Io(error) => write!(f, "файл: {error}"),
            Self::Json(error) => write!(f, "файл с записями повреждён: {error}"),
            Self::Random(error) => write!(f, "генератор случайных чисел: {error}"),
            Self::Hash(error) => write!(f, "хеширование пароля: {error}"),
            Self::Token(error) => write!(f, "токен: {error}"),
            Self::Secret(message) => write!(f, "секрет подписи: {message}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Random(error) => Some(error),
            Self::Hash(error) => Some(error),
            Self::Token(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<getrandom::Error> for Error {
    fn from(error: getrandom::Error) -> Self {
        Self::Random(error)
    }
}

impl From<argon2::password_hash::Error> for Error {
    fn from(error: argon2::password_hash::Error) -> Self {
        Self::Hash(error)
    }
}

impl From<jsonwebtoken::errors::Error> for Error {
    fn from(error: jsonwebtoken::errors::Error) -> Self {
        Self::Token(error)
    }
}
