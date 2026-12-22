//! Эталонные решения задач урока 15.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::time::Duration;

use reqwest::{Method, StatusCode};

/// Задача 1. Называет класс ответа по коду состояния.
pub fn describe(status: StatusCode) -> &'static str {
    if status.is_informational() {
        "информационный"
    } else if status.is_success() {
        "успех"
    } else if status.is_redirection() {
        "перенаправление"
    } else if status.is_client_error() {
        "ошибка клиента"
    } else if status.is_server_error() {
        "ошибка сервера"
    } else {
        "неизвестно"
    }
}

/// Задача 2. Превращает заголовок `Retry-After` с числом секунд в длительность.
pub fn retry_after(value: Option<&str>) -> Option<Duration> {
    let seconds = value?.parse::<u64>().ok()?;

    Some(Duration::from_secs(seconds))
}

/// Задача 3. Разрешает повтор только идемпотентным запросам по временной причине.
pub fn should_retry(method: &Method, status: Option<StatusCode>) -> bool {
    const TRANSIENT: [StatusCode; 4] = [
        StatusCode::TOO_MANY_REQUESTS,
        StatusCode::BAD_GATEWAY,
        StatusCode::SERVICE_UNAVAILABLE,
        StatusCode::GATEWAY_TIMEOUT,
    ];

    if !method.is_idempotent() {
        return false;
    }
    match status {
        None => true,
        Some(code) => TRANSIENT.contains(&code),
    }
}

/// Задача 4. Пауза перед повтором номер `attempt` с учётом случайной добавки.
pub fn backoff(attempt: u32, jitter: Duration) -> Duration {
    let base = Duration::from_millis(200) * 2u32.pow(attempt.min(5));

    base.min(Duration::from_secs(5)) + jitter
}

/// Задача 5 со звёздочкой. Паузы перед повторами по журналу ответов.
pub fn retry_plan(outcomes: &[Result<StatusCode, ()>], method: &Method) -> Vec<Duration> {
    let mut plan = Vec::new();
    for outcome in outcomes {
        let status = outcome.ok().copied();
        if plan.len() == 3 || !should_retry(method, status) {
            break;
        }
        plan.push(backoff(plan.len() as u32, Duration::ZERO));
    }
    plan
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
