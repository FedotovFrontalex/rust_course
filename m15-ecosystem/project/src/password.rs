//! Пароли: хранится только отпечаток, а проверка идёт за постоянное время (урок 15.6).

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier},
};

use crate::error::{Error, Result};

/// Хеширует пароль: Argon2id со случайной солью, результат — строка формата PHC.
///
/// # Errors
///
/// Возвращает [`Error::Hash`], если генератор соли отказал или параметры хеширования
/// недопустимы.
pub fn hash(password: &str, argon2: &Argon2<'_>) -> Result<String> {
    Ok(argon2.hash_password(password.as_bytes())?.to_string())
}

/// Проверяет пароль по сохранённой строке. Повреждённая строка считается неверным паролем:
/// отказ в обоих случаях выглядит одинаково.
pub fn verify(hash: &str, password: &str, argon2: &Argon2<'_>) -> bool {
    PasswordHash::new(hash)
        .is_ok_and(|parsed| argon2.verify_password(password.as_bytes(), &parsed).is_ok())
}

/// Проверяет длину пароля в символах, а не в байтах.
///
/// # Errors
///
/// Возвращает [`Error::WeakPassword`], если пароль короче `min_length`.
pub fn check_length(password: &str, min_length: usize) -> Result<()> {
    if password.chars().count() < min_length {
        Err(Error::WeakPassword(min_length))
    } else {
        Ok(())
    }
}
