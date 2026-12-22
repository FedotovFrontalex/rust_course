//! Эталонные решения задач урока 12.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::time::{Duration, Instant};

/// Задача 1. Таймаут уничтожает не успевший таймер.
pub async fn answer_or_none(delay: Duration, limit: Duration) -> Option<u64> {
    match tokio::time::timeout(limit, tokio::time::sleep(delay)).await {
        Ok(_) => Some(delay.as_millis() as u64),
        Err(_) => None,
    }
}

/// Задача 2. Победившая ветвь даёт строку, проигравшая отменяется.
pub async fn first_ready(left: Duration, right: Duration) -> &'static str {
    tokio::select! {
        _ = tokio::time::sleep(left) => "левая",
        _ = tokio::time::sleep(right) => "правая",
    }
}

/// Задача 3. Такты идут, пока не наступит крайний срок.
pub async fn ticks_before(period: Duration, until: Duration) -> u32 {
    let start = tokio::time::Instant::now();
    let deadline = start + until;
    let mut ticks = 0;
    let mut next = start + period;

    while next <= deadline {
        tokio::time::sleep_until(next).await;
        ticks += 1;
        next += period;
    }

    // дожидаемся крайнего срока, чтобы вызов длился 
    tokio::time::sleep_until(deadline).await;

    ticks
}

/// Задача 4. Каждое ожидание — под своим таймаутом, по очереди.
pub async fn responses_in_time(delays: Vec<Duration>, limit: Duration) -> usize {
    let mut in_time = 0;

    for delay in delays {
        if tokio::time::timeout(limit, tokio::time::sleep(delay)).await.is_ok() {
            in_time += 1;
        }
    }

    in_time
}

/// Задача 5 со звёздочкой. Первый такт интервала наступает сразу — его пропускают.
pub async fn steady_ticks(period: Duration, count: u32) -> Duration {
    let start = Instant::now();
    let mut ticks = tokio::time::interval(period);

    ticks.tick().await;

    for _ in 0..count {
        ticks.tick().await;
    }

    start.elapsed()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
