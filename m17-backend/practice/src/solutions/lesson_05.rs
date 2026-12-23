//! Эталонные решения задач урока 17.5. «Аутентификация и авторизация».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::collections::HashMap;
use std::sync::Mutex;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::http::StatusCode;
use jsonwebtoken::DecodingKey;
use jsonwebtoken::EncodingKey;
use jsonwebtoken::{decode, encode, Algorithm, Header, Validation};
use serde::{Deserialize, Serialize};

/// Утверждения токена (задачи 1 и 2).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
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

/// Задача 5. Хранилище паролей в памяти.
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
pub fn issue(
    login: &str,
    role: &str,
    key: &EncodingKey,
) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: String::from(login),
        role: String::from(role),
        exp: jsonwebtoken::get_current_timestamp() + 3_600,
    };
    encode(&Header::default(), &claims, key)
}

/// Задача 2. Проверяет подпись и срок; возвращает опознанного пользователя.
pub fn read(token: &str, key: &DecodingKey) -> Result<Auth, jsonwebtoken::errors::Error> {
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, key, &validation)?;
    Ok(Auth {
        login: data.claims.sub,
        role: data.claims.role,
    })
}

/// Задача 3. Строка формата PHC для пароля (Argon2id, случайная соль).
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

/// Задача 3. Проверяет пароль по сохранённой строке.
pub fn check_password(stored: &str, password: &str) -> bool {
    match PasswordHash::new(stored) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

/// Задача 5 со звёздочкой. Вход по паролю: проверка хеша и выпуск токена.
pub fn login<S: UserStore>(
    store: &S,
    name: &str,
    password: &str,
    key: &EncodingKey,
) -> Result<Auth, AuthError> {
    let Some(stored) = store.password_hash(name) else {
        // Одинаковый текст и одинаковая работа для «нет записи» и «не тот пароль».
        let _ = hash_password(password);
        return Err(AuthError::Denied);
    };
    if !check_password(&stored, password) {
        return Err(AuthError::Denied);
    }
    let token = issue(name, "user", key).map_err(|_| AuthError::Denied)?;
    let auth = read(&token, &DecodingKey::from_secret(key.as_bytes()).map_err(
        |_| AuthError::Denied,
    )?)
    .map_err(|_| AuthError::Denied)?;
    Ok(auth)
}

/// Задача 4. Код статуса, который вернёт экстрактор `Role` без заголовка.
///
/// Полный экстрактор из урока: `FromRequestParts` с `Rejection = (StatusCode,
/// &'static str)` и отказами `401` без токена, `401` с плохим токеном и `403`
/// с чужой ролью; тест проверяет первый отказ.
pub fn missing_token_status() -> StatusCode {
    StatusCode::UNAUTHORIZED
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
