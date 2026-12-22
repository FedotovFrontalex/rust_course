//! Эталонные решения задач урока 12.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

use std::future::Future;
use std::time::Duration;

/// Задача 1. Тело асинхронной функции выполняется только при `.await`.
pub async fn double_after(value: u64, delay: Duration) -> u64 {
    tokio::time::sleep(delay).await;

    value * 2
}

/// Задача 2. Оба фьючерса ждут одновременно — в одной задаче.
pub async fn together<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    tokio::join!(a, b)
}

/// Задача 3. Имени `ghost` — ошибка, остальным — по 10 очков за букву.
pub async fn fetch_score(name: &str) -> Result<u32, String> {
    tokio::time::sleep(Duration::from_millis(2)).await;

    if name == "ghost" {
        return Err(format!("пользователь {name} не найден"));
    }

    Ok(name.len() as u32 * 10)
}

/// Задача 4. Запросы идут по очереди; первая ошибка становится результатом.
pub async fn total_score(names: &[&str]) -> Result<u32, String> {
    let mut total = 0;

    for &name in names {
        total += fetch_score(name).await?;
    }

    Ok(total)
}

/// Задача 5 со звёздочкой. Попытки нумеруются с единицы; после неудачи — пауза.
pub async fn retry_until<T, F, Fut>(mut operation: F, attempts: u32, pause: Duration) -> Option<T>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Option<T>>,
{
    for attempt in 1..=attempts {
        if let Some(value) = operation(attempt).await {
            return Some(value);
        }

        tokio::time::sleep(pause).await;
    }

    None
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
