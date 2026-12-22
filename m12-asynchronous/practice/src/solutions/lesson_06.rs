//! Эталонные решения задач урока 12.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::future::ready;
use std::time::Duration;

use futures::stream::{self, StreamExt};
use tokio_stream::wrappers::IntervalStream;

/// Задача 1. Адаптер ленив: работу начинает `collect`.
pub async fn double_stream(values: Vec<i32>) -> Vec<i32> {
    stream::iter(values).map(|value| value * 2).collect().await
}

/// Задача 2. `unfold` выдаёт число и новое состояние, а ниже нуля завершается.
pub async fn count_down(from: i32) -> Vec<i32> {
    stream::unfold(from, |left| async move {
        if left < 0 {
            None
        } else {
            Some((left, left - 1))
        }
    })
    .collect()
    .await
}

/// Задача 3. Первый элемент отфильтрованного потока — или `None`.
pub async fn first_even(values: Vec<i32>) -> Option<i32> {
    stream::iter(values).filter(|value| ready(value % 2 == 0)).next().await
}

/// Задача 4. Не больше двух ожиданий одновременно; порядок — по готовности.
pub async fn process_limited(delays: Vec<u64>) -> Vec<u64> {
    stream::iter(delays)
        .map(|delay| async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            delay
        })
        .buffer_unordered(2)
        .collect()
        .await
}

/// Задача 5 со звёздочкой. Поток тактов обрывает фьючерс крайнего срока.
pub async fn ticks_until(period: Duration, until: Duration) -> usize {
    let start = tokio::time::Instant::now();
    let deadline = start + until;
    let mut ticks = 0;
    let mut next = start; // первый тик интервала — сразу

    while next < deadline {
        tokio::time::sleep_until(next).await;
        ticks += 1;
        next += period;
    }

    // дожидаемся крайнего срока, чтобы вызов длился 
    tokio::time::sleep_until(deadline).await;

    ticks
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
