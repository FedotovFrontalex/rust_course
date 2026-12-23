//! Задачи урока 17.4. «Транзакции и конкурентность».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Транзакции, журнал запросов и один запрос вместо N+1 — база в памяти.
//! Задача 5 — со звёздочкой.

use std::future::Future;
use std::pin::Pin;

use sqlx::SqlitePool;

/// Почему перевод не состоялся (задача 2).
#[derive(Debug, PartialEq)]
pub enum TransferError {
    /// Нет счёта или недостаточно средств.
    Rejected,
}

/// Задача 1. Схема: `accounts` с двумя стартовыми записями и `query_log`.
#[allow(unused_variables)]
pub async fn create_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Перевод в транзакции; отказ — откат и `TransferError::Rejected`.
#[allow(unused_variables)]
pub async fn transfer(
    pool: &SqlitePool,
    from: i64,
    to: i64,
    sum: i64,
) -> Result<(), TransferError> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Пишет строку в журнал запросов.
#[allow(unused_variables)]
pub async fn log_query(pool: &SqlitePool, text: &str) -> Result<(), sqlx::Error> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 3. Сколько записей в журнале.
#[allow(unused_variables)]
pub async fn calls(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Владельцы по списку номеров одним запросом.
#[allow(unused_variables)]
pub async fn owners_of(pool: &SqlitePool, ids: &[i64]) -> Result<Vec<String>, sqlx::Error> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Выполняет `work` и пишет в журнал число запросов,
/// которое `work` вернул; возвращает число записей в журнале.
#[allow(unused_variables)]
pub async fn with_log<F, Fut>(
    pool: &SqlitePool,
    log_text: &str,
    work: F,
) -> Result<i64, sqlx::Error>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<usize, sqlx::Error>>,
{
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

/// Будущее `work` живёт столько, сколько нужно вызывающему.
pub type WorkFuture = Pin<Box<dyn Future<Output = Result<usize, sqlx::Error>> + Send>>;

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
