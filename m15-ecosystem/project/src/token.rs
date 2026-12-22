//! Токены доступа: где живёт секрет, как выпускается и проверяется токен (урок 15.6).

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use getrandom::fill;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Переменная окружения с секретом подписи: любая строка не короче 32 байт.
pub const SECRET_ENV: &str = "ACCOUNTS_SECRET";

/// Файл с секретом внутри каталога данных.
pub const SECRET_FILE: &str = "secret.key";

/// Длина создаваемого ключа в байтах.
pub const SECRET_LEN: usize = 32;

/// Минимальная длина секрета в байтах.
const SECRET_MIN: usize = 32;

/// Утверждения токена доступа.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    /// Имя для входа.
    pub sub: String,
    /// Право администратора.
    pub admin: bool,
    /// Время выпуска: секунды с 1 января 1970 года.
    pub iat: i64,
    /// Срок действия: секунды с 1 января 1970 года.
    pub exp: i64,
}

/// Секрет подписи токенов. `Debug` не показывает байты — секрет не должен попадать в журналы.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Vec<u8>);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([скрыт])")
    }
}

impl Secret {
    /// Берёт секрет из значения `from_env` — его прочитали из переменной [`SECRET_ENV`], — иначе
    /// из файла [`SECRET_FILE`] в каталоге `data_dir`; нет файла — создаёт его из генератора
    /// операционной системы.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Secret`], если значение переменной короче 32 байт, [`Error::Random`],
    /// если генератор отказал, и [`Error::Io`], если файл не удалось прочитать или создать.
    pub fn load(from_env: Option<&str>, data_dir: &Path) -> Result<Self> {
        if let Some(text) = from_env {
            if text.len() < SECRET_MIN {
                return Err(Error::Secret(String::from("нужно не меньше 32 байт")));
            }
            return Ok(Self(text.as_bytes().to_vec()));
        }
        let path = data_dir.join(SECRET_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Self(decode_hex(text.trim())?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::create(&path),
            Err(error) => Err(Error::Io(error)),
        }
    }

    /// Байты секрета — для ключей подписи.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn create(path: &Path) -> Result<Self> {
        let mut bytes = [0u8; SECRET_LEN];
        fill(&mut bytes)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, hex::encode(bytes))?;
        Ok(Self(bytes.to_vec()))
    }
}

/// Читает шестнадцатеричный текст; повреждённый файл — ошибка.
fn decode_hex(text: &str) -> Result<Vec<u8>> {
    hex::decode(text).map_err(|error| Error::Secret(format!("файл повреждён: {error}")))
}

/// Выпускает токен HS256 с утверждениями `sub`, `admin`, `iat` и `exp`.
///
/// # Errors
///
/// Возвращает [`Error::Token`], если подписать не удалось.
pub fn issue(login: &str, admin: bool, now: i64, seconds: u64, secret: &[u8]) -> Result<String> {
    let claims = Claims {
        sub: String::from(login),
        admin,
        iat: now,
        exp: now + seconds as i64,
    };
    let key = EncodingKey::from_secret(secret)?;
    Ok(encode(&Header::default(), &claims, &key)?)
}

/// Проверяет подпись и срок токена и возвращает его утверждения.
///
/// # Errors
///
/// Возвращает [`Error::Token`] с причиной отказа: `InvalidSignature`, `ExpiredSignature` и
/// другие.
pub fn verify(token: &str, secret: &[u8]) -> Result<Claims> {
    let key = DecodingKey::from_secret(secret)?;
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)?;
    Ok(data.claims)
}
