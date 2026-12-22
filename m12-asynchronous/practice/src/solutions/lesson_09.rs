//! Эталонные решения задач урока 12.9.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_09`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tokio_util::task::AbortOnDropHandle;

/// Задача 1. Сигнал прерывает ожидание между раундами.
pub async fn stop_when_cancelled(token: CancellationToken) -> u32 {
    let mut rounds = 0;

    loop {
        tokio::select! {
            _ = token.cancelled() => return rounds,
            _ = tokio::time::sleep(Duration::from_millis(5)) => rounds += 1,
        }
    }
}

/// Задача 2. Проверка перед каждым шагом; освобождение ресурса — после цикла, на любом выходе.
pub async fn run_steps(token: CancellationToken, steps: u32, closed: Arc<AtomicBool>) -> u32 {
    let mut done = 0;

    for step in 1..=steps {
        if token.is_cancelled() {
            break;
        }

        tokio::time::sleep(Duration::from_millis(5)).await;
        done = step;
    }

    closed.store(true, Ordering::Release);
    done
}

/// Задача 3. Отмена дочернего токена не трогает корень; отмена корня останавливает всех.
pub fn stop_one(count: usize, index: usize) -> (bool, Vec<bool>) {
    let root = CancellationToken::new();
    let children: Vec<CancellationToken> = (0..count).map(|_| root.child_token()).collect();

    children[index].cancel();
    let root_after_child = root.is_cancelled();

    root.cancel();
    let children_after_root = children.iter().map(|child| child.is_cancelled()).collect();

    (root_after_child, children_after_root)
}

/// Задача 4. Обёртка отменяет задачу, когда её уничтожат вместе с владельцем.
pub fn spawn_guarded(value: u64, finished: Arc<AtomicBool>) -> AbortOnDropHandle<u64> {
    let task = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(30)).await;
        finished.store(true, Ordering::Release);
        value
    });

    AbortOnDropHandle::new(task)
}

/// Задача 5 со звёздочкой. Вектор живёт вне фьючерса под таймаутом и переживает его.
pub async fn drain_within(
    rx: mpsc::Receiver<u64>, token: CancellationToken, limit: Duration,
) -> Vec<u64> {
    let mut values = Vec::new();
    let drain = async {
        let mut rx = rx;

        loop {
            tokio::select! {
                _ = token.cancelled() => break,
                value = rx.recv() => match value {
                    Some(value) => values.push(value),
                    None => break,
                },
            }
        }
    };

    let _ = tokio::time::timeout(limit, drain).await;

    values
}

#[cfg(test)]
#[path = "../lesson_09_tests.rs"]
mod tests;
