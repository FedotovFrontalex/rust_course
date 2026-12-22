//! Тесты к задачам урока 17.4: база в памяти, транзакции и журнал.

use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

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
async fn schema_has_two_accounts() {
    let pool = fresh_pool().await;
    let owners = owners_of(&pool, &[1, 2]).await.expect("запрос прошёл");
    assert_eq!(owners, [String::from("анна"), String::from("олег")]);
}

#[tokio::test]
async fn transfer_moves_money_atomically() {
    let pool = fresh_pool().await;
    transfer(&pool, 1, 2, 200).await.expect("перевод прошёл");

    let row: (i64,) = sqlx::query_as("SELECT amount FROM accounts WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("запрос прошёл");
    assert_eq!(row.0, 300);
}

#[tokio::test]
async fn transfer_rejects_and_rolls_back() {
    let pool = fresh_pool().await;
    let error = transfer(&pool, 1, 2, 10_000).await.expect_err("недостаточно средств");
    assert_eq!(error, TransferError::Rejected);
    let error = transfer(&pool, 1, 99, 10).await.expect_err("нет счёта");
    assert_eq!(error, TransferError::Rejected);

    let row: (i64,) = sqlx::query_as("SELECT amount FROM accounts WHERE id = 2")
        .fetch_one(&pool)
        .await
        .expect("запрос прошёл");
    assert_eq!(row.0, 300, "отказавший перевод ничего не изменил");
}

#[tokio::test]
async fn query_log_grows() {
    let pool = fresh_pool().await;
    log_query(&pool, "первый").await.expect("запись");
    log_query(&pool, "второй").await.expect("запись");
    log_query(&pool, "третий").await.expect("запись");
    assert_eq!(calls(&pool).await.expect("запрос прошёл"), 3);
}

#[tokio::test]
async fn with_log_records_the_number_of_queries() {
    let pool = fresh_pool().await;
    let work = || async {
        for _ in 0..3 {
            log_query(&pool, "внутри").await?;
        }
        Ok::<usize, sqlx::Error>(3)
    };
    let logged = with_log(&pool, "три запроса", work)
        .await
        .expect("работа завершена");
    assert_eq!(logged, 4);
    assert_eq!(calls(&pool).await.expect("запрос прошёл"), 4);
}

#[tokio::test]
async fn owners_of_answers_by_ids() {
    let pool = fresh_pool().await;
    let owners = owners_of(&pool, &[2, 1]).await.expect("запрос прошёл");
    assert_eq!(owners, [String::from("олег"), String::from("анна")]);
    let owners = owners_of(&pool, &[]).await.expect("запрос прошёл");
    assert!(owners.is_empty());
}
