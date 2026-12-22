//! Задачи урока 17.5. «Аутентификация и авторизация».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Токены JWT, пароли Argon2 и собственный экстрактор — без сети.
//! Задача 5 — со звёздочкой.

use std::collections::HashMap;
use std::sync::Mutex;

use axum::http::StatusCode;
use jsonwebtoken::DecodingKey;
use jsonwebtoken::EncodingKey;

/// Утверждения токена (задачи 1 и 2).
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    /// Имя пользователя.
    pub sub: String,
    /// Роль: `admin` или `user`.
    pub role: String,
    /// Срок действия: секунды с 1 января 1970 года.
    pub exp: u64,
}

/// Опознанный пользователь (задачи 2 и 5).
#[derive(Debug, PartialEq)]
pub struct Auth {
    /// Имя пользователя.
    pub login: String,
    /// Роль.
    pub role: String,
}

/// Отказ входа (задача 5).
#[derive(Debug, PartialEq)]
pub enum AuthError {
    /// Неверный пароль или нет записи.
    Denied,
}

/// Граница хранилища записей (задача 5).
pub trait UserStore: Send + Sync {
    /// Парольная строка формата PHC по имени.
    fn password_hash(&self, name: &str) -> Option<String>;
}

/// Задача 5. Хранилище заметок из урока 17.2, упрощённое до паролей.
#[derive(Debug, Default)]
pub struct MemoryUsers {
    /// Парольные строки по именам.
    pub users: Mutex<HashMap<String, String>>,
}

impl UserStore for MemoryUsers {
    fn password_hash(&self, name: &str) -> Option<String> {
        let users = self.users.lock().expect("мьютекс свободен");
        users.get(name).cloned()
    }
}

/// Задача 1. Выпускает токен HS256 с утверждениями `sub`, `role` и `exp` через час.
#[allow(unused_variables)]
pub fn issue(
    login: &str,
    role: &str,
    key: &EncodingKey,
) -> Result<String, jsonwebtoken::errors::Error> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Проверяет подпись и срок; возвращает опознанного пользователя.
#[allow(unused_variables)]
pub fn read(token: &str, key: &DecodingKey) -> Result<Auth, jsonwebtoken::errors::Error> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Строка формата PHC для пароля (Argon2id, случайная соль).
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

/// Задача 5 со звёздочкой. Вход по паролю: проверка хеша и выпуск токена.
#[allow(unused_variables)]
pub fn login<S: UserStore>(
    store: &S,
    name: &str,
    password: &str,
    key: &EncodingKey,
) -> Result<Auth, AuthError> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Задача 4. Код статуса, который вернёт экстрактор `Role` без заголовка.
#[allow(unused_variables)]
pub fn missing_token_status() -> StatusCode {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
