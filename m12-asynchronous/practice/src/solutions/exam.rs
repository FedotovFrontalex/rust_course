//! Эталонные решения практических задач экзамена по Модулю 12.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinSet;

/// Задача 1. Зеркало: отвечает через 5–24 мс; адрес с `bad` возвращает ошибку.
pub async fn mirror(url: String) -> Result<usize, String> {
    let delay = url.len() as u64 % 20 + 5;
    tokio::time::sleep(Duration::from_millis(delay)).await;

    if url.contains("bad") {
        Err(format!("{url} недоступно"))
    } else {
        Ok(url.len())
    }
}

/// Задача 1. Возврат из функции уничтожает набор — остальные задачи отменяются.
pub async fn first_ready(mirrors: Vec<String>) -> Option<(String, usize)> {
    let mut tasks = JoinSet::new();

    for url in mirrors {
        tasks.spawn(async move {
            mirror(url.clone()).await.map(|size| (url, size))
        });
    }

    while let Some(result) = tasks.join_next().await {
        if let Ok((url, size)) = result.expect("задача не паниковала") {
            return Some((url, size));
        }
    }

    None
}

/// Задача 2. Работники заканчивают сами: все отправители уничтожены, и `recv` даёт `None`.
pub async fn doubled_all(values: Vec<u32>, workers: usize, capacity: usize) -> Vec<u32> {
    assert!(workers > 0, "число задач должно быть положительным");
    assert!(capacity > 0, "предел канала должен быть положительным");

    let (sender, receiver) = mpsc::channel::<u32>(capacity);
    let mut tasks = JoinSet::new();

    // `Receiver` не клонируется: работники делят один приёмник под `Arc<Mutex>`.
    let receiver = std::sync::Arc::new(tokio::sync::Mutex::new(receiver));

    for _ in 0..workers {
        let incoming = receiver.clone();

        tasks.spawn(async move {
            let mut doubled = Vec::new();

            loop {
                let value = { incoming.lock().await.recv().await };
                match value {
                    Some(value) => doubled.push(value * 2),
                    None => break,
                }
            }

            doubled
        });
    }

    drop(receiver);

    for value in values {
        if sender.send(value).await.is_err() {
            break;
        }
    }

    drop(sender);

    let mut doubled = Vec::new();

    while let Some(part) = tasks.join_next().await {
        doubled.extend(part.expect("задача не паниковала"));
    }

    doubled.sort_unstable();
    doubled
}

/// Задача 3. Цикл опроса — фьючерс под таймаутом: истёкшее время даёт `false`.
pub async fn poll_until_ready(
    probe: impl AsyncFn() -> bool, pause: Duration, limit: Duration,
) -> bool {
    let polling = async {
        loop {
            if probe().await {
                return true;
            }

            tokio::time::sleep(pause).await;
        }
    };

    tokio::time::timeout(limit, polling).await.unwrap_or(false)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
