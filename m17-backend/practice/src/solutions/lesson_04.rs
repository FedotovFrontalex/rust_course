//! Эталонные решения задач урока 17.4. «Транзакции и конкурентность».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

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
pub async fn create_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS accounts (
            id INTEGER PRIMARY KEY,
            owner TEXT NOT NULL,
            amount INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS query_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            text TEXT NOT NULL,
            queries INTEGER NOT NULL,
            at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        INSERT INTO accounts (id, owner, amount)
        VALUES (1, 'анна', 500), (2, 'олег', 300);",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Задача 2. Перевод в транзакции; отказ — откат и `TransferError::Rejected`.
pub async fn transfer(
    pool: &SqlitePool,
    from: i64,
    to: i64,
    sum: i64,
) -> Result<(), TransferError> {
    let mut tx = pool.begin().await.map_err(|_| TransferError::Rejected)?;
    let taken = sqlx::query(
        "UPDATE accounts SET amount = amount - $1 WHERE id = $2 AND amount >= $1",
    )
    .bind(sum)
    .bind(from)
    .execute(&mut *tx)
    .await
    .map_err(|_| TransferError::Rejected)?;
    let credited = sqlx::query(
        "UPDATE accounts SET amount = amount + $1 WHERE id = $2 AND EXISTS (
             SELECT 1 FROM accounts WHERE id = $2
         )",
    )
    .bind(sum)
    .bind(to)
    .execute(&mut *tx)
    .await
    .map_err(|_| TransferError::Rejected)?;
    if taken.rows_affected() == 0 || credited.rows_affected() == 0 {
        tx.rollback().await.map_err(|_| TransferError::Rejected)?;
        return Err(TransferError::Rejected);
    }
    tx.commit().await.map_err(|_| TransferError::Rejected)?;
    Ok(())
}

/// Задача 3. Пишет строку в журнал запросов.
pub async fn log_query(pool: &SqlitePool, text: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO query_log (text, queries) VALUES ($1, 1)")
        .bind(text)
        .execute(pool)
        .await?;
    Ok(())
}

/// Задача 3. Сколько записей в журнале.
pub async fn calls(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM query_log")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// Задача 4. Владельцы по списку номеров одним запросом.
pub async fn owners_of(pool: &SqlitePool, ids: &[i64]) -> Result<Vec<String>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let json = serde_json::to_string(ids).expect("номера сериализуются");
    // key — номер элемента в массиве: порядок ответа повторяет порядок списка.
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT accounts.owner FROM json_each(?1) AS item
         JOIN accounts ON accounts.id = item.value
         ORDER BY item.key",
    )
    .bind(json)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(owner,)| owner).collect())
}

/// Задача 5 со звёздочкой. Выполняет `work` и пишет в журнал число запросов.
pub async fn with_log<F, Fut>(
    pool: &SqlitePool,
    log_text: &str,
    work: F,
) -> Result<i64, sqlx::Error>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<usize, sqlx::Error>>,
{
    let queries = work().await?;
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO query_log (text, queries) VALUES ($1, $2)")
        .bind(log_text)
        .bind(queries as i64)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM query_log")
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// Пин-защёлка: будущее `work` живёт столько, сколько нужно вызывающему.
pub type WorkFuture = Pin<Box<dyn Future<Output = Result<usize, sqlx::Error>> + Send>>;

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
