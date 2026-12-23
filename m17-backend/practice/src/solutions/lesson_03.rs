//! Эталонные решения задач урока 17.3. «Базы данных».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

/// Пул на одно соединение с базой в памяти; схема создаётся задачей 1.
pub async fn memory_pool() -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    create_schema(&pool).await?;
    Ok(pool)
}

/// Задача 1. Схема задач: `id`, `title`, `done` со значением по умолчанию.
pub async fn create_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            done INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Задача 2. Вставка задачи; номер новой строки — из `RETURNING id`.
pub async fn add_task(pool: &SqlitePool, title: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO tasks (title) VALUES ($1) RETURNING id",
    )
    .bind(title)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Задача 2. Сколько задач ещё не выполнено.
pub async fn count_open(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tasks WHERE done = 0",
    )
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Задача 3. Отмечает задачу выполненной; `false`, если задачи нет.
pub async fn mark_done(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("UPDATE tasks SET done = 1 WHERE id = $1 AND done = 0")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// Задача 4. Заголовки невыполненных задач по возрастанию номеров.
pub async fn open_titles(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT title FROM tasks WHERE done = 0 ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(title,)| title).collect())
}

/// Задача 5 со звёздочкой. Поиск по подстроке без учёта регистра;
/// подстрока уходит в запрос параметром, а не склейкой строк.
pub async fn search(pool: &SqlitePool, needle: &str) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT title FROM tasks WHERE title LIKE '%' || $1 || '%'",
    )
    .bind(needle)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(title,)| title).collect())
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
