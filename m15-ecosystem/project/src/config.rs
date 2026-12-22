//! Настройки утилиты: файл TOML, значения по умолчанию и проверка.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use serde::Deserialize;

use crate::error::{Error, Result};

/// Имя файла настроек в текущем каталоге.
pub const DEFAULT_FILE: &str = "accounts.toml";

/// Переменная окружения с путём к файлу настроек.
pub const CONFIG_ENV: &str = "ACCOUNTS_CONFIG";

/// Срок токена по умолчанию: 15 минут.
pub const DEFAULT_TOKEN_SECONDS: u64 = 900;

/// Файл настроек целиком; пропущенные поля заменяются значениями по умолчанию.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RawConfig {
    data_dir: Option<PathBuf>,
    token_seconds: Option<u64>,
    log: Option<String>,
    password: PasswordSection,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PasswordSection {
    memory_kib: Option<u32>,
    passes: Option<u32>,
    lanes: Option<u32>,
    min_length: Option<usize>,
}

/// Параметры Argon2 и требование к длине пароля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordConfig {
    /// Память в килобайтах на один вызов (`m`).
    pub memory_kib: u32,
    /// Число проходов (`t`).
    pub passes: u32,
    /// Число веток (`p`).
    pub lanes: u32,
    /// Минимальная длина пароля в символах.
    pub min_length: usize,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        // Минимальные значения из руководства OWASP — те же, что у `Argon2::default()`.
        Self {
            memory_kib: 19_456,
            passes: 2,
            lanes: 1,
            min_length: 8,
        }
    }
}

/// Проверенные настройки утилиты.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Каталог с файлом записей и ключом подписи.
    pub data_dir: PathBuf,
    /// Срок жизни токена доступа в секундах.
    pub token_seconds: u64,
    /// Порог событий журнала в формате `EnvFilter` (урок 15.3).
    pub log: String,
    /// Параметры паролей.
    pub password: PasswordConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("data"),
            token_seconds: DEFAULT_TOKEN_SECONDS,
            log: String::from("info"),
            password: PasswordConfig::default(),
        }
    }
}

impl Config {
    /// Разбирает текст TOML и проверяет значения.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если текст не разобрался, встретилось неизвестное поле
    /// или значения недопустимы.
    pub fn from_toml(text: &str) -> Result<Self> {
        let raw: RawConfig =
            toml::from_str(text).map_err(|error| Error::Config(error.to_string()))?;
        let defaults = Self::default();
        let password = PasswordConfig {
            memory_kib: raw.password.memory_kib.unwrap_or(defaults.password.memory_kib),
            passes: raw.password.passes.unwrap_or(defaults.password.passes),
            lanes: raw.password.lanes.unwrap_or(defaults.password.lanes),
            min_length: raw.password.min_length.unwrap_or(defaults.password.min_length),
        };
        let config = Self {
            data_dir: raw.data_dir.unwrap_or(defaults.data_dir),
            token_seconds: raw.token_seconds.unwrap_or(defaults.token_seconds),
            log: raw.log.unwrap_or(defaults.log),
            password,
        };
        config.validate()?;
        Ok(config)
    }

    /// Загружает настройки из файла.
    ///
    /// Явный путь важнее всего: нет такого файла — ошибка. Без явного пути берётся переменная
    /// окружения [`CONFIG_ENV`], затем [`DEFAULT_FILE`] в текущем каталоге; нет и его —
    /// настройки по умолчанию.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если явный файл не найден или настройки недопустимы,
    /// и [`Error::Io`], если файл не удалось прочитать.
    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = match explicit {
            Some(path) => Some(path.to_path_buf()),
            None => std::env::var_os(CONFIG_ENV).map(PathBuf::from),
        };
        let Some(path) = path else {
            return match fs::read_to_string(DEFAULT_FILE) {
                Ok(text) => Self::from_toml(&text),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
                Err(error) => Err(Error::Io(error)),
            };
        };
        if !path.exists() {
            return Err(Error::Config(format!("файл настроек не найден: {}", path.display())));
        }
        let text = fs::read_to_string(&path)?;
        Self::from_toml(&text)
    }

    /// Собирает хеширование паролей с параметрами из настроек.
    ///
    /// # Errors
    ///
    /// Возвращает [`Error::Config`], если параметры Argon2 недопустимы: памяти меньше,
    /// чем восемь килобайт на каждую ветку, или число проходов меньше единицы.
    pub fn argon2(&self) -> Result<Argon2<'static>> {
        let password = &self.password;
        let params = Params::new(password.memory_kib, password.passes, password.lanes, None)
            .map_err(|error| Error::Config(format!("password: {error}")))?;
        Ok(Argon2::new(Algorithm::default(), Version::default(), params))
    }

    fn validate(&self) -> Result<()> {
        if self.token_seconds == 0 {
            return Err(Error::Config(String::from("token_seconds должен быть больше нуля")));
        }
        if self.password.min_length == 0 {
            return Err(Error::Config(String::from(
                "password.min_length должен быть больше нуля",
            )));
        }
        self.argon2()?;
        Ok(())
    }
}
