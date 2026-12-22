//! Тесты к практическим задачам экзамена по Модулю 12.
//!
//! Время в тестах остановлено: паузы длятся мгновенно.

use std::cell::Cell;
use std::time::Duration;

use super::*;

#[tokio::test(start_paused = true)]
async fn first_ready_takes_the_fastest_good_mirror() {
    let mirrors = vec!["bad-1".to_string(), "good".to_string(), "x-bad".to_string()];

    assert_eq!(first_ready(mirrors).await, Some(("good".to_string(), 4)));
}

#[tokio::test(start_paused = true)]
async fn first_ready_gives_up_when_every_mirror_fails() {
    let mirrors = vec!["bad-1".to_string(), "bad-2".to_string()];

    assert_eq!(first_ready(mirrors).await, None);
}

#[tokio::test]
async fn first_ready_handles_no_mirrors() {
    assert_eq!(first_ready(Vec::new()).await, None);
}

#[tokio::test(start_paused = true)]
async fn doubled_all_works_with_several_workers() {
    let values: Vec<u32> = (0..20).collect();
    let expected: Vec<u32> = (0..40).step_by(2).collect();

    assert_eq!(doubled_all(values, 3, 2).await, expected);
}

#[tokio::test(start_paused = true)]
async fn doubled_all_works_with_one_worker() {
    assert_eq!(doubled_all(vec![5, 1, 4], 1, 1).await, vec![2, 8, 10]);
}

#[tokio::test]
async fn doubled_all_handles_no_values() {
    assert_eq!(doubled_all(Vec::new(), 2, 4).await, Vec::<u32>::new());
}

#[tokio::test(start_paused = true)]
async fn poll_until_ready_stops_at_the_first_ready_answer() {
    let calls = Cell::new(0);
    let probe = async || {
        calls.set(calls.get() + 1);
        calls.get() >= 4
    };

    let ready = poll_until_ready(probe, Duration::from_millis(300), Duration::from_secs(10)).await;

    assert!(ready);
    assert_eq!(calls.get(), 4);
}

#[tokio::test(start_paused = true)]
async fn poll_until_ready_gives_up_at_the_limit() {
    let calls = Cell::new(0);
    let probe = async || {
        calls.set(calls.get() + 1);
        false
    };

    let ready = poll_until_ready(probe, Duration::from_millis(400), Duration::from_secs(1)).await;

    assert!(!ready);
    assert_eq!(calls.get(), 3);
}

#[tokio::test(start_paused = true)]
async fn poll_until_ready_returns_at_once_when_ready() {
    let calls = Cell::new(0);
    let probe = async || {
        calls.set(calls.get() + 1);
        true
    };

    let ready = poll_until_ready(probe, Duration::from_secs(5), Duration::from_secs(10)).await;

    assert!(ready);
    assert_eq!(calls.get(), 1);
}
