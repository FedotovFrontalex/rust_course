//! Эталонные решения задач урока 12.8.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

/// Задача 1. Внутренний типаж приложения: `dyn` и `spawn` не нужны.
#[allow(async_fn_in_trait)]
pub trait Fetch {
    /// Возвращает запись по имени или ошибку `Err`, если записи нет.
    async fn fetch(&self, name: &str) -> Result<String, String>;
}

/// Задача 1. Источник в памяти: знает только имя `ada`.
pub struct MemoryFetch;

impl Fetch for MemoryFetch {
    async fn fetch(&self, name: &str) -> Result<String, String> {
        if name == "ada" {
            Ok(format!("запись {name}"))
        } else {
            Err(format!("запись {name} не найдена"))
        }
    }
}

/// Задача 1. Первая ошибка становится результатом всей функции.
pub async fn fetch_all<S: Fetch>(source: &S, names: &[&str]) -> Result<Vec<String>, String> {
    let mut records = Vec::with_capacity(names.len());

    for &name in names {
        records.push(source.fetch(name).await?);
    }

    Ok(records)
}

/// Задача 2. Метод обещает `Send`, поэтому фьючерс можно отдать задаче.
pub trait Timer {
    /// Возвращает число через 5 мс.
    fn wait(&self) -> impl Future<Output = u64> + Send;
}

/// Задача 2. Таймер с заданным ответом.
pub struct Later(pub u64);

impl Timer for Later {
    async fn wait(&self) -> u64 {
        tokio::time::sleep(Duration::from_millis(5)).await;

        self.0
    }
}

/// Задача 3. Типаж совместим с `dyn`: метод возвращает коробочную фьючерс.
pub trait Job {
    /// Возвращает результат работы через 5 мс.
    fn run(&self) -> Pin<Box<dyn Future<Output = u64> + Send + '_>>;
}

/// Готовая работа: результат сразу, без ожидания.
pub struct Now(pub u64);

impl Job for Now {
    fn run(&self) -> Pin<Box<dyn Future<Output = u64> + Send + '_>> {
        Box::pin(async move { self.0 })
    }
}

/// Задача 3. Работа, которая занимает 5 мс.
pub struct Ping(pub u64);

impl Job for Ping {
    fn run(&self) -> Pin<Box<dyn Future<Output = u64> + Send + '_>> {
        Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(5)).await;
            self.0
        })
    }
}

/// Задача 4. Каждая ступень ждёт следующую — рекурсивный вызов упакован в `Box`.
pub async fn sum_to(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        n + Box::pin(sum_to(n - 1)).await
    }
}

/// Задача 5 со звёздочкой. Фьючерс замыкания живёт до конца `.await`.
pub async fn retry<T>(attempts: u32, operation: impl AsyncFn() -> Option<T>) -> Option<T> {
    for _ in 0..attempts {
        if let Some(value) = operation().await {
            return Some(value);
        }
    }

    None
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
