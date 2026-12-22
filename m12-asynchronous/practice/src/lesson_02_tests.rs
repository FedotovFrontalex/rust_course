//! Тесты к задачам урока 12.2: асинхронные функции, ошибки и одновременное ожидание.

use std::cell::Cell;
use std::future::ready;
use std::time::{Duration, Instant};

use super::*;

#[tokio::test]
async fn double_after_doubles_the_value() {
    assert_eq!(double_after(21, Duration::from_millis(5)).await, 42);
    assert_eq!(double_after(0, Duration::from_millis(1)).await, 0);
}

#[tokio::test]
async fn double_after_waits_the_delay() {
    let start = Instant::now();

    double_after(5, Duration::from_millis(30)).await;

    assert!(start.elapsed() >= Duration::from_millis(25));
}

#[tokio::test]
async fn together_waits_both_futures_at_once() {
    let start = Instant::now();

    let result = together(
        tokio::time::sleep(Duration::from_millis(80)),
        tokio::time::sleep(Duration::from_millis(80)),
    )
    .await;

    assert_eq!(result, ((), ()));
    assert!(start.elapsed() < Duration::from_millis(150), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn together_returns_both_results() {
    assert_eq!(together(ready(3), ready("три")).await, (3, "три"));

    let (value, unit) = together(ready(2), tokio::time::sleep(Duration::from_millis(1))).await;

    assert_eq!((value, unit), (2, ()));
}

#[tokio::test]
async fn fetch_score_counts_ten_points_per_character() {
    assert_eq!(fetch_score("ada").await, Ok(30));
    assert_eq!(fetch_score("").await, Ok(0));
}

#[tokio::test]
async fn fetch_score_rejects_a_ghost() {
    let message = fetch_score("ghost").await.expect_err("у ghost нет очков");

    assert!(message.contains("ghost"), "получилось {message:?}");
}

#[tokio::test]
async fn total_score_sums_every_name() {
    assert_eq!(total_score(&["ada", "linus"]).await, Ok(80));
    assert_eq!(total_score(&[]).await, Ok(0));
}

#[tokio::test]
async fn total_score_fails_when_a_name_is_unknown() {
    let message = total_score(&["ada", "ghost", "linus"]).await.expect_err("ghost не найден");

    assert!(message.contains("ghost"), "получилось {message:?}");
}

#[tokio::test]
async fn retry_until_stops_at_the_first_success() {
    let calls = Cell::new(0);
    let operation = |attempt: u32| {
        calls.set(calls.get() + 1);
        async move { if attempt >= 3 { Some(attempt) } else { None } }
    };

    let result = retry_until(operation, 5, Duration::from_millis(1)).await;

    assert_eq!(result, Some(3));
    assert_eq!(calls.get(), 3);
}

#[tokio::test]
async fn retry_until_gives_up_after_the_last_attempt() {
    let calls = Cell::new(0);
    let operation = |_: u32| {
        calls.set(calls.get() + 1);
        async { None }
    };

    let result: Option<u32> = retry_until(operation, 4, Duration::from_millis(1)).await;

    assert_eq!(result, None);
    assert_eq!(calls.get(), 4);
}

#[tokio::test]
async fn retry_until_makes_no_attempt_without_attempts() {
    let calls = Cell::new(0);
    let operation = |_: u32| {
        calls.set(calls.get() + 1);
        async { Some(1) }
    };

    let result = retry_until(operation, 0, Duration::from_millis(1)).await;

    assert_eq!(result, None);
    assert_eq!(calls.get(), 0);
}
