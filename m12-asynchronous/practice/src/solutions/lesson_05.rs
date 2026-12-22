//! Эталонные решения задач урока 12.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Задача 1. Блокировка удерживается только на время увеличения.
pub async fn shared_counter(workers: u32, steps: u32) -> u32 {
    let counter = Arc::new(tokio::sync::Mutex::new(0_u32));
    let mut tasks = tokio::task::JoinSet::new();

    for _ in 0..workers {
        let counter = Arc::clone(&counter);

        tasks.spawn(async move {
            for _ in 0..steps {
                let mut value = counter.lock().await;
                *value += 1;
            }
        });
    }

    while tasks.join_next().await.is_some() {}

    *counter.lock().await
}

/// Задача 2. Канал закрывается, когда уничтожены все отправители.
pub async fn collect_results(count: usize) -> Vec<u64> {
    let (sender, mut receiver) = tokio::sync::mpsc::channel::<u64>(16);
    let mut tasks = tokio::task::JoinSet::new();

    for index in 1..=count {
        let sender = sender.clone();

        tasks.spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            let _ = sender.send((index * 2) as u64).await;
        });
    }

    drop(sender);

    let mut results = Vec::with_capacity(count);

    while let Some(value) = receiver.recv().await {
        results.push(value);
    }

    while tasks.join_next().await.is_some() {}

    results.sort();

    results
}

/// Задача 3. Ответ приходит через `oneshot`; молчание работника — ошибка.
pub async fn ask_worker(value: u64, worker_exists: bool) -> Result<u64, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();

    tokio::spawn(async move {
        if !worker_exists {
            return;
        }

        tokio::time::sleep(Duration::from_millis(5)).await;
        let _ = sender.send(value * 2);
    });

    receiver.await.map_err(|_| "работник не ответил".to_string())
}

/// Задача 4. Каждый подписчик получает свою копию сообщения.
pub async fn fan_out(message: u32, listeners: usize) -> usize {
    let (sender, _) = tokio::sync::broadcast::channel::<u32>(16);
    let mut tasks = tokio::task::JoinSet::new();

    for _ in 0..listeners {
        let mut receiver = sender.subscribe();

        tasks.spawn(async move {
            if let Ok(value) = receiver.recv().await {
                value == message
            } else {
                false
            }
        });
    }

    let _ = sender.send(message);

    let mut heard = 0;

    while let Some(result) = tasks.join_next().await {
        if result.unwrap_or(false) {
            heard += 1;
        }
    }

    heard
}

/// Задача 5 со звёздочкой. Максимум считается атомарно, разрешение освобождается при выходе.
pub async fn limited_jobs(jobs: u32, permits: usize) -> usize {
    let semaphore = Arc::new(tokio::sync::Semaphore::new(permits));
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let mut tasks = tokio::task::JoinSet::new();

    for _ in 0..jobs {
        let semaphore = Arc::clone(&semaphore);
        let active = Arc::clone(&active);
        let peak = Arc::clone(&peak);

        tasks.spawn(async move {
            let _permit = semaphore.acquire_owned().await.expect("семафор не закрыт");

            let running = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(running, Ordering::SeqCst);

            tokio::time::sleep(Duration::from_millis(5)).await;

            active.fetch_sub(1, Ordering::SeqCst);
        });
    }

    while tasks.join_next().await.is_some() {}

    peak.load(Ordering::SeqCst)
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
