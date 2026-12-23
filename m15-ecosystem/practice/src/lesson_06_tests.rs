//! Тесты к задачам урока 15.6.

use serde::Serialize;

use super::*;

/// Утверждения токена без срока — для проверки обязательности `exp`.
#[derive(Serialize)]
struct WithoutExpiration {
    sub: String,
    admin: bool,
}

#[test]
fn hex_digest_hashes_the_empty_string() {
    assert_eq!(
        hex_digest(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn hex_digest_hashes_cyrillic_text() {
    let expected = "e58f1e8c55fa105bdd3f40e5037eb0b039b5998d52c05e6cd98878dd2da5cab2";
    assert_eq!(hex_digest("привет"), expected);
}

#[test]
fn hex_digest_changes_completely_after_a_small_edit() {
    let first = hex_digest("привет");
    let second = hex_digest("привет!");
    assert_eq!(first.len(), 64);
    assert_eq!(second.len(), 64);
    assert_ne!(first, second);
}

#[test]
fn sign_webhook_matches_the_reference_signature() {
    let signature = sign_webhook("ключ вебхука".as_bytes(), r#"{"id": 42}"#);
    assert_eq!(
        signature,
        "83557767231d08fb19198eeaf561f46a339f27c69fd64e36961626c19f9be411"
    );
}

#[test]
fn sign_webhook_depends_on_the_body() {
    let secret = "ключ вебхука".as_bytes();
    let first = sign_webhook(secret, r#"{"id": 42}"#);
    let second = sign_webhook(secret, r#"{"id": 43}"#);
    assert_eq!(
        second,
        "91f3b141dcf17bf9c187d43d5c006980bb802a4934082fa635c3a66ec44d7f1b"
    );
    assert_ne!(first, second);
}

#[test]
fn webhook_is_valid_accepts_only_the_right_signature() {
    let secret = "ключ вебхука".as_bytes();
    let signature = sign_webhook(secret, r#"{"id": 42}"#);
    assert!(webhook_is_valid(secret, r#"{"id": 42}"#, &signature));
    assert!(!webhook_is_valid(secret, r#"{"id": 43}"#, &signature));
    assert!(!webhook_is_valid("другой ключ".as_bytes(), r#"{"id": 42}"#, &signature));
}

#[test]
fn webhook_is_valid_rejects_text_that_is_not_a_signature() {
    assert!(!webhook_is_valid(b"secret", r#"{"id": 42}"#, "не подпись"));
    assert!(!webhook_is_valid(b"secret", r#"{"id": 42}"#, ""));
}

#[test]
fn hash_password_returns_a_phc_string() {
    let stored = hash_password("правильная лошадка").expect("соль получена");
    assert!(
        stored.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{stored}"
    );
    assert_eq!(stored.len(), 97);
}

#[test]
fn hash_password_uses_a_random_salt() {
    let first = hash_password("правильная лошадка").expect("соль получена");
    let second = hash_password("правильная лошадка").expect("соль получена");
    assert_ne!(first, second);
}

#[test]
fn check_password_accepts_only_the_right_password() {
    let stored = hash_password("правильная лошадка").expect("соль получена");
    assert!(check_password(&stored, "правильная лошадка"));
    assert!(!check_password(&stored, "неправильная"));
    assert!(!check_password(&stored, "Правильная лошадка"));
}

#[test]
fn check_password_rejects_a_damaged_string() {
    assert!(!check_password("пароль", "пароль"));
    assert!(!check_password("", "пароль"));
}

#[test]
fn random_token_has_two_hex_characters_per_byte() {
    let token = random_token(16).expect("генератор работает");
    assert_eq!(token.len(), 32);
    assert!(
        token.chars().all(|character| character.is_ascii_hexdigit()),
        "{token}"
    );
}

#[test]
fn random_token_accepts_other_lengths() {
    assert_eq!(random_token(32).expect("генератор работает").len(), 64);
    assert_eq!(random_token(0).expect("генератор работает").len(), 0);
}

#[test]
fn random_token_never_repeats() {
    let first = random_token(32).expect("генератор работает");
    let second = random_token(32).expect("генератор работает");
    assert_ne!(first, second);
}

#[test]
fn issue_token_produces_three_base64_parts() {
    let token = issue_token("anna", true, 4_000_000_000, &[7u8; 32]).expect("подписано");
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[2].len(), 43);
}

#[test]
fn read_token_returns_the_claims_of_a_valid_token() {
    let secret = [7u8; 32];
    let token = issue_token("anna", true, 4_000_000_000, &secret).expect("подписано");
    let claims = read_token(&token, &secret).expect("подпись верна");
    assert_eq!(claims.sub, "anna");
    assert_eq!(claims.exp, 4_000_000_000);
    assert!(claims.admin);
}

#[test]
fn read_token_rejects_another_secret() {
    let secret = [7u8; 32];
    let token = issue_token("anna", false, 4_000_000_000, &secret).expect("подписано");
    let error = read_token(&token, &[8u8; 32]).expect_err("ключ не тот");
    assert_eq!(
        error.kind(),
        &jsonwebtoken::errors::ErrorKind::InvalidSignature
    );
}

#[test]
fn read_token_rejects_an_expired_token() {
    let secret = [7u8; 32];
    let token = issue_token("anna", true, 1_000, &secret).expect("подписано");
    let error = read_token(&token, &secret).expect_err("срок истёк");
    assert_eq!(
        error.kind(),
        &jsonwebtoken::errors::ErrorKind::ExpiredSignature
    );
}

#[test]
fn read_token_requires_the_expiration_claim() {
    let secret = [7u8; 32];
    let claims = WithoutExpiration {
        sub: String::from("anna"),
        admin: true,
    };
    let key = jsonwebtoken::EncodingKey::from_secret(&secret).expect("ключ годится");
    let issued = jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &key);
    let token = issued.expect("токен подписан");
    let error = read_token(&token, &secret).expect_err("без exp не читается");
    // Вид ошибки зависит от версии jsonwebtoken; важно, что отказ назвал отсутствие `exp`.
    assert!(error.to_string().contains("exp"), "{error}");
}
