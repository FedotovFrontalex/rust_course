//! Задачи урока 12.8. Async в типажах.
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.

use std::future::Future;
use std::pin::Pin;

/// Задача 1. Источник данных с асинхронным методом.
// Учебный типаж: предупреждение `async_fn_in_trait` напоминает библиотекам,
// что для такого фьючерса нельзя потребовать `Send`.
#[allow(async_fn_in_trait)]
pub trait Fetch {
    /// Возвращает запись по имени или ошибку `Err`, если записи нет.
    async fn fetch(&self, name: &str) -> Result<String, String>;
}

/// Задача 1. Источник в памяти: знает только имя `ada`.
pub struct MemoryFetch;

impl Fetch for MemoryFetch {
    #[allow(unused_variables)]
    async fn fetch(&self, name: &str) -> Result<String, String> {
        // TODO: решите задачу 1
        todo!()
    }
}

/// Задача 1. Запрашивает у `source` все имена по очереди; первая ошибка становится результатом.
#[allow(unused_variables)]
pub async fn fetch_all<S: Fetch>(source: &S, names: &[&str]) -> Result<Vec<String>, String> {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Таймер, чей метод возвращает фьючерс с обещанием `Send`.
pub trait Timer {
    /// Возвращает число через 5 мс.
    fn wait(&self) -> impl Future<Output = u64> + Send;
}

/// Задача 2. Таймер с заданным ответом.
pub struct Later(pub u64);

impl Timer for Later {
    fn wait(&self) -> impl Future<Output = u64> + Send {
        // TODO: решите задачу 2
        async move { todo!("решите задачу") }
    }
}

/// Задача 3. Работа, которую можно сложить в список вместе с другими: типаж совместим с `dyn`.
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
        // TODO: решите задачу 3
        todo!()
    }
}

/// Задача 4. Сумма `0 + 1 + … + n` рекурсивно: каждая ступень ждёт следующую.
#[allow(unused_variables)]
pub async fn sum_to(n: u64) -> u64 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. До `attempts` раз вызывает `operation`;
/// `Some` — успех, `None` — новая попытка. Когда попытки исчерпаны — `None`.
#[allow(unused_variables)]
pub async fn retry<T>(attempts: u32, operation: impl AsyncFn() -> Option<T>) -> Option<T> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
