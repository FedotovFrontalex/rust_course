//! Эталонные решения задач урока 16.7. «TLS и путь запроса».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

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
pub fn steps_for(url: &str) -> Vec<Step> {
    let rest = match url.strip_prefix("https://") {
        Some(rest) => return vec![Step::Dns, Step::Tcp, Step::Tls, Step::Http],
        None => url,
    };
    match rest.strip_prefix("http://") {
        Some(_) => vec![Step::Dns, Step::Tcp, Step::Http],
        None => Vec::new(),
    }
}

/// Задача 2. Действителен ли сертификат в момент `now`.
pub fn is_valid_period(not_before: i64, not_after: i64, now: i64) -> bool {
    now >= not_before && now <= not_after
}

/// Задача 3. Кто завершает TLS.
pub fn termination_choice(has_proxy: bool, is_https: bool) -> &'static str {
    match (has_proxy, is_https) {
        (true, true) => "TLS завершает прокси-сервер",
        (false, true) => "TLS завершает приложение",
        _ => "TLS не нужен",
    }
}

/// Задача 4. Выбор ALPN: порядок сервера важнее.
pub fn alpn_pick(server: &[&str], client: &[&str]) -> Option<String> {
    for offered in server {
        if client.contains(offered) {
            return Some(String::from(*offered));
        }
    }
    None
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
pub fn decide_protocol(alpn: Option<&str>) -> Protocol {
    match alpn {
        Some("h2") => Protocol::Http2,
        _ => Protocol::Http1,
    }
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
