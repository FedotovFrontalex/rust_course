//! Задачи урока 17.3. «Базы данных».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! SQLite в памяти и рантайм-запросы `sqlx`; сеть не открывается, но сборке
//! нужны C-инструменты: SQLite собирается из исходников. Задача 5 — со
//! звёздочкой.

use sqlx::SqlitePool;

/// Пул на одно соединение с базой в памяти; схема создаётся задачей 1.
///
/// # Errors
///
/// Возвращает ошибку `sqlx`, если соединение не открылось.
pub async fn memory_pool() -> Result<SqlitePool, sqlx::Error> {
    // TODO: соберите пул (урок показывает как), когда задача 1 решена
    todo!("соберите пул и вызовите create_schema")
}

/// Задача 1. Схема задач: `id`, `title`, `done` со значением по умолчанию.
#[allow(unused_variables)]
pub async fn create_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Вставка задачи; номер новой строки — из `RETURNING id`.
#[allow(unused_variables)]
pub async fn add_task(pool: &SqlitePool, title: &str) -> Result<i64, sqlx::Error> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 2. Сколько задач ещё не выполнено.
#[allow(unused_variables)]
pub async fn count_open(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Отмечает задачу выполненной; `false`, если задачи нет.
#[allow(unused_variables)]
pub async fn mark_done(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Заголовки невыполненных задач по возрастанию номеров.
#[allow(unused_variables)]
pub async fn open_titles(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Поиск по подстроке без учёта регистра;
/// подстрока уходит в запрос параметром, а не склейкой строк.
#[allow(unused_variables)]
pub async fn search(pool: &SqlitePool, needle: &str) -> Result<Vec<String>, sqlx::Error> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
