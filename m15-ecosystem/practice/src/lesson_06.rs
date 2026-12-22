//! Задачи урока 15.6. «Криптография».
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Хеширование, подпись вебхука, пароль, случайный токен и токен доступа.
//! Задача 5 — со звёздочкой.

use serde::{Deserialize, Serialize};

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
#[allow(unused_variables)]
pub fn hex_digest(text: &str) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Подпись вебхука: HMAC-SHA256 от тела в шестнадцатеричном виде.
#[allow(unused_variables)]
pub fn sign_webhook(secret: &[u8], body: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 2. Проверяет подпись вебхука за постоянное время.
#[allow(unused_variables)]
pub fn webhook_is_valid(secret: &[u8], body: &str, signature: &str) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Отпечаток пароля: строка формата PHC со случайной солью.
#[allow(unused_variables)]
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 3. Проверяет пароль по сохранённой строке.
#[allow(unused_variables)]
pub fn check_password(stored: &str, password: &str) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Случайный токен: байты генератора операционной системы в шестнадцатеричном виде.
#[allow(unused_variables)]
pub fn random_token(bytes: usize) -> Result<String, getrandom::Error> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Выпускает токен доступа HS256.
#[allow(unused_variables)]
pub fn issue_token(
    subject: &str,
    admin: bool,
    exp: u64,
    secret: &[u8],
) -> Result<String, jsonwebtoken::errors::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 5 со звёздочкой. Проверяет токен и возвращает утверждения.
#[allow(unused_variables)]
pub fn read_token(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
