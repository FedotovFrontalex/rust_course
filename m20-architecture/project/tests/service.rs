//! Интеграционные тесты сервиса.

use tasks_release::{Config, InMemoryStore, ServiceError, TaskStore};

#[test]
fn config_reads_env_with_defaults() {
    let config = Config::from_pairs(&[]).expect("конфигурация");
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 8080);
    assert_eq!(config.address(), "127.0.0.1:8080");
}

#[test]
fn config_reads_host_and_port() {
    let config = Config::from_pairs(&[("HOST", "0.0.0.0"), ("PORT", "9000")]).expect("конфигурация");
    assert_eq!(config.address(), "0.0.0.0:9000");
}

#[test]
fn config_rejects_bad_port() {
    assert_eq!(
        Config::from_pairs(&[("PORT", "восемьдесят")]),
        Err(tasks_release::ConfigError::BadPort {
            value: String::from("восемьдесят"),
        })
    );
}

#[test]
fn store_creates_and_lists() {
    let mut store = InMemoryStore::new();
    let first = store.create("первая").expect("создание");
    assert_eq!(first.id, 1);
    let _ = store.create("вторая").expect("создание");
    assert_eq!(store.list().len(), 2);
}

#[test]
fn store_rejects_empty_title() {
    let mut store = InMemoryStore::new();
    assert_eq!(
        store.create("   "),
        Err(ServiceError::BadRequest {
            reason: String::from("текст пуст"),
        })
    );
}

#[test]
fn store_deletes_or_reports_not_found() {
    let mut store = InMemoryStore::new();
    let task = store.create("задача").expect("создание");
    assert_eq!(store.delete(task.id), Ok(()));
    assert_eq!(store.delete(99), Err(ServiceError::NotFound { id: 99 }));
}

#[test]
fn errors_map_to_http_statuses() {
    assert_eq!(ServiceError::NotFound { id: 1 }.http_status(), 404);
    assert_eq!(
        ServiceError::BadRequest {
            reason: String::from("текст пуст"),
        }
        .http_status(),
        400
    );
    assert_eq!(ServiceError::Internal.http_status(), 500);
    assert_eq!(
        ServiceError::NotFound { id: 3 }.display(),
        "задача 3 не найдена"
    );
}
