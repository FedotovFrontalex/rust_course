//! Эталонные решения задач урока 12.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

use std::thread;
use std::time::{Duration, Instant};

/// Задача 1. Поток на каждое ожидание; время считается до `join` последнего.
pub fn wait_in_threads(delays: &[Duration]) -> Duration {
    let start = Instant::now();

    let handles: Vec<_> = delays
        .iter()
        .map(|&delay| thread::spawn(move || thread::sleep(delay)))
        .collect();

    for handle in handles {
        handle.join().expect("поток не паниковал");
    }

    start.elapsed()
}

/// Задача 2. Задача на каждое ожидание: паузы идут одновременно.
pub async fn wait_in_tasks(delays: Vec<Duration>) -> Duration {
    let start = Instant::now();

    let handles: Vec<_> = delays
        .into_iter()
        .map(|delay| tokio::spawn(async move { tokio::time::sleep(delay).await }))
        .collect();

    for handle in handles {
        handle.await.expect("задача не паниковала");
    }

    start.elapsed()
}

/// Задача 3. Задержка ответа зависит от длины имени сайта.
pub async fn ping_all(sites: Vec<String>) -> usize {
    let handles: Vec<_> = sites
        .into_iter()
        .map(|site| {
            let delay = Duration::from_millis(10 + site.len() as u64 * 5);
            tokio::spawn(async move { tokio::time::sleep(delay).await })
        })
        .collect();

    let asked = handles.len();

    for handle in handles {
        handle.await.expect("задача не паниковала");
    }

    asked
}

/// Задача 4. `await` в цикле — ожидания идут строго по очереди.
pub async fn warm_up(sites: &[&str], delay: Duration) -> u32 {
    let mut warmed_up = 0;

    for _site in sites {
        tokio::time::sleep(delay).await;
        warmed_up += 1;
    }

    warmed_up
}

/// Задача 5 со звёздочкой. Волна не начинается, пока не кончилась предыдущая.
pub async fn in_waves(count: usize, delay: Duration, waves: usize) -> usize {
    let mut total = 0;

    for _ in 0..waves {
        let handles: Vec<_> = (0..count)
            .map(|_| tokio::spawn(async move { tokio::time::sleep(delay).await }))
            .collect();

        for handle in handles {
            handle.await.expect("задача не паниковала");
        }

        total += count;
    }

    total
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
