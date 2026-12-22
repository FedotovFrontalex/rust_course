//! Задачи урока 16.7. «TLS и путь запроса».
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.
//!
//! Путь запроса, сроки сертификатов, ALPN и выбор движка — без сети.
//! Задача 5 — со звёздочкой.

/// Шаг пути запроса (задача 1).
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Имя узла превращается в адрес.
    Dns,
    /// Соединение по адресу и порту.
    Tcp,
    /// Рукопожатие TLS.
    Tls,
    /// Запрос и ответ.
    Http,
}

/// Задача 1. Шаги запроса по адресу.
#[allow(unused_variables)]
pub fn steps_for(url: &str) -> Vec<Step> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Действителен ли сертификат в момент `now`.
#[allow(unused_variables)]
pub fn is_valid_period(not_before: i64, not_after: i64, now: i64) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Кто завершает TLS.
#[allow(unused_variables)]
pub fn termination_choice(has_proxy: bool, is_https: bool) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Выбор ALPN: порядок сервера важнее.
#[allow(unused_variables)]
pub fn alpn_pick(server: &[&str], client: &[&str]) -> Option<String> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Движок, выбранный по ALPN (задача 5).
#[derive(Debug, PartialEq)]
pub enum Protocol {
    /// HTTP/1.1.
    Http1,
    /// HTTP/2.
    Http2,
}

/// Задача 5 со звёздочкой. Движок по результату ALPN.
#[allow(unused_variables)]
pub fn decide_protocol(alpn: Option<&str>) -> Protocol {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
