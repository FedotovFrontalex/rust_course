//! Тесты к задачам урока 17.3: база в памяти, схема и запросы.

use sqlx::sqlite::SqlitePoolOptions;

use super::*;

/// Пул со свежей схемой для теста.
async fn fresh_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("пул открыт");
    create_schema(&pool).await.expect("схема создана");
    pool
}

#[tokio::test]
async fn schema_is_idempotent() {
    let pool = fresh_pool().await;
    create_schema(&pool).await.expect("схема создаётся повторно");
    assert_eq!(count_open(&pool).await.expect("запрос прошёл"), 0);
}

#[tokio::test]
async fn add_task_increments_ids_and_counts() {
    let pool = fresh_pool().await;
    let first = add_task(&pool, "выучить sqlx").await.expect("вставка");
    let second = add_task(&pool, "перейти на PostgreSQL").await.expect("вставка");
    let third = add_task(&pool, "написать тесты").await.expect("вставка");
    assert_eq!((first, second, third), (1, 2, 3));
    assert_eq!(count_open(&pool).await.expect("запрос прошёл"), 3);
}

#[tokio::test]
async fn mark_done_reports_whether_the_row_existed() {
    let pool = fresh_pool().await;
    let id = add_task(&pool, "отметить меня").await.expect("вставка");

    assert!(mark_done(&pool, id).await.expect("запрос прошёл"));
    assert!(!mark_done(&pool, id).await.expect("запрос прошёл"));
    assert!(!mark_done(&pool, 999).await.expect("запрос прошёл"));
    assert_eq!(count_open(&pool).await.expect("запрос прошёл"), 0);
}

#[tokio::test]
async fn open_titles_keeps_order_and_skips_done() {
    let pool = fresh_pool().await;
    let done = add_task(&pool, "выполненная").await.expect("вставка");
    add_task(&pool, "выучить sqlx").await.expect("вставка");
    add_task(&pool, "перейти на PostgreSQL").await.expect("вставка");
    mark_done(&pool, done).await.expect("отметка");

    let titles = open_titles(&pool).await.expect("запрос прошёл");
    assert_eq!(
        titles,
        [
            String::from("выучить sqlx"),
            String::from("перейти на PostgreSQL")
        ]
    );
}

#[tokio::test]
async fn search_ignores_case_and_uses_parameters() {
    let pool = fresh_pool().await;
    add_task(&pool, "выучить sqlx").await.expect("вставка");
    add_task(&pool, "перейти на PostgreSQL").await.expect("вставка");
    add_task(&pool, "написать тесты").await.expect("вставка");

    let found = search(&pool, "SQL").await.expect("запрос прошёл");
    assert_eq!(
        found,
        [
            String::from("выучить sqlx"),
            String::from("перейти на PostgreSQL")
        ]
    );
    let found = search(&pool, "пере").await.expect("запрос прошёл");
    assert_eq!(found, [String::from("перейти на PostgreSQL")]);
    let found = search(&pool, "нет такого").await.expect("запрос прошёл");
    assert!(found.is_empty());
}
