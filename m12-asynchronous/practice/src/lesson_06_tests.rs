//! Тесты к задачам урока 12.6: адаптеры потоков, `unfold` и ограниченная обработка.

use std::time::{Duration, Instant};

use super::*;

#[tokio::test]
async fn double_stream_doubles_every_value() {
    assert_eq!(double_stream(vec![1, 2, 3]).await, vec![2, 4, 6]);
    assert_eq!(double_stream(Vec::new()).await, Vec::<i32>::new());
}

#[tokio::test]
async fn count_down_ends_at_zero() {
    assert_eq!(count_down(3).await, vec![3, 2, 1, 0]);
    assert_eq!(count_down(0).await, vec![0]);
}

#[tokio::test]
async fn count_down_handles_negative_numbers() {
    assert_eq!(count_down(-1).await, Vec::<i32>::new());
}

#[tokio::test]
async fn first_even_finds_the_first_match() {
    assert_eq!(first_even(vec![1, 3, 4, 6]).await, Some(4));
}

#[tokio::test]
async fn first_even_handles_no_match() {
    assert_eq!(first_even(vec![1, 3, 5]).await, None);
    assert_eq!(first_even(Vec::new()).await, None);
}

#[tokio::test]
async fn process_limited_returns_results_in_completion_order() {
    let start = Instant::now();

    assert_eq!(
        process_limited(vec![50, 10, 20, 30]).await,
        vec![10, 20, 50, 30]
    );

    assert!(start.elapsed() < Duration::from_millis(150), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn process_limited_handles_no_delays() {
    assert_eq!(process_limited(Vec::new()).await, Vec::<u64>::new());
}

#[tokio::test]
async fn ticks_until_stops_at_the_deadline() {
    let start = Instant::now();

    let ticks = ticks_until(Duration::from_millis(20), Duration::from_millis(90)).await;

    assert_eq!(ticks, 5);
    assert!(start.elapsed() < Duration::from_millis(400), "получилось {:?}", start.elapsed());
}
