//! Тесты к задачам урока 17.5: токены, пароли и отказ входа.

use jsonwebtoken::DecodingKey;
use jsonwebtoken::EncodingKey;

use super::*;

/// Секрет тестов: длина — часть требований.
const SECRET: &str = "секрет длиной не меньше тридцати двух символов";

fn keys() -> (EncodingKey, DecodingKey) {
    let encoding = EncodingKey::from_secret(SECRET.as_bytes()).expect("ключ собран");
    let decoding = DecodingKey::from_secret(SECRET.as_bytes()).expect("ключ собран");
    (encoding, decoding)
}

#[tokio::test]
async fn issue_makes_a_readable_token() {
    let (encoding, decoding) = keys();
    let token = issue("anna", "admin", &encoding).expect("токен подписан");
    assert_eq!(token.split('.').count(), 3);

    let auth = read(&token, &decoding).expect("токен верен");
    assert_eq!(auth.login, "anna");
    assert_eq!(auth.role, "admin");
}

#[tokio::test]
async fn foreign_key_is_rejected() {
    let (encoding, _) = keys();
    let token = issue("anna", "admin", &encoding).expect("токен подписан");

    let other = EncodingKey::from_secret(b"совсем другой секрет".as_slice()).expect("ключ собран");
    assert!(read(&token, &other).is_err());
}

#[test]
fn password_hash_is_a_phc_string() {
    let stored = hash_password("правильная лошадка").expect("соль получена");
    assert!(stored.starts_with("$argon2id$"), "{stored}");
    assert_eq!(stored.len(), 97);
}

#[test]
fn check_password_accepts_only_the_right_password() {
    let stored = hash_password("правильная лошадка").expect("соль получена");
    assert!(check_password(&stored, "правильная лошадка"));
    assert!(!check_password(&stored, "неправильная"));
    assert!(!check_password("пароль", "пароль"));
}

#[tokio::test]
async fn login_denies_wrong_passwords() {
    let store = MemoryUsers::default();
    let hash = hash_password("правильная лошадка").expect("соль получена");
    store
        .users
        .lock()
        .expect("мьютекс свободен")
        .insert(String::from("anna"), hash);
    let (encoding, _) = keys();

    let auth = login(&store, "anna", "правильная лошадка", &encoding)
        .expect("пароль верен");
    assert_eq!(auth.login, "anna");

    let error = login(&store, "anna", "неправильная", &encoding)
        .expect_err("пароль не тот");
    assert_eq!(error, AuthError::Denied);
    let error = login(&store, "bob", "любой", &encoding).expect_err("нет записи");
    assert_eq!(error, AuthError::Denied);
}

#[test]
fn missing_token_is_unauthorized() {
    assert_eq!(missing_token_status(), StatusCode::UNAUTHORIZED);
}
