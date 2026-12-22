//! Эталонные решения задач урока 15.6. «Криптография».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use getrandom::fill;
use hmac::{Hmac, KeyInit, Mac};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// Утверждения токена доступа (задача 5).
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// О ком утверждение.
    pub sub: String,
    /// Срок действия: секунды с 1 января 1970 года.
    pub exp: u64,
    /// Право администратора.
    pub admin: bool,
}

/// Задача 1. Отпечаток текста: SHA-256 в шестнадцатеричном виде.
pub fn hex_digest(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

/// Задача 2. Подпись вебхука: HMAC-SHA256 от тела в шестнадцатеричном виде.
pub fn sign_webhook(secret: &[u8], body: &str) -> String {
    let mut signer = HmacSha256::new_from_slice(secret).expect("ключ HMAC любой длины");
    signer.update(body.as_bytes());
    hex::encode(signer.finalize().into_bytes())
}

/// Задача 2. Проверяет подпись вебхука за постоянное время.
pub fn webhook_is_valid(secret: &[u8], body: &str, signature: &str) -> bool {
    let Ok(expected) = hex::decode(signature) else {
        return false;
    };
    let mut checker = HmacSha256::new_from_slice(secret).expect("ключ HMAC любой длины");
    checker.update(body.as_bytes());
    checker.verify_slice(&expected).is_ok()
}

/// Задача 3. Отпечаток пароля: строка формата PHC со случайной солью.
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default().hash_password(password.as_bytes())?.to_string())
}

/// Задача 3. Проверяет пароль по сохранённой строке.
pub fn check_password(stored: &str, password: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    let verdict = Argon2::default().verify_password(password.as_bytes(), &parsed);
    verdict.is_ok()
}

/// Задача 4. Случайный токен: байты генератора операционной системы в шестнадцатеричном виде.
pub fn random_token(bytes: usize) -> Result<String, getrandom::Error> {
    let mut buffer = vec![0u8; bytes];
    fill(&mut buffer)?;
    Ok(hex::encode(buffer))
}

/// Задача 5 со звёздочкой. Выпускает токен доступа HS256.
pub fn issue_token(
    subject: &str,
    admin: bool,
    exp: u64,
    secret: &[u8],
) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: String::from(subject),
        exp,
        admin,
    };
    let key = EncodingKey::from_secret(secret)?;
    encode(&Header::default(), &claims, &key)
}

/// Задача 5 со звёздочкой. Проверяет токен и возвращает утверждения.
pub fn read_token(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
    let key = DecodingKey::from_secret(secret)?;
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)?;
    Ok(data.claims)
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
