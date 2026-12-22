//! Тесты к задачам урока 12.1: ожидание в потоках, в задачах и по очереди.

use std::time::{Duration, Instant};

use super::*;

#[test]
fn wait_in_threads_waits_for_the_longest_delay() {
    let start = Instant::now();
    let delays = [30, 10, 20].map(Duration::from_millis);

    assert!(wait_in_threads(&delays) >= Duration::from_millis(25));
    assert!(start.elapsed() >= Duration::from_millis(25));
}

#[test]
fn wait_in_threads_runs_threads_simultaneously() {
    let delays: Vec<Duration> = (1..=50).map(|_| Duration::from_millis(20)).collect();

    let elapsed = wait_in_threads(&delays);

    assert!(elapsed < Duration::from_millis(500), "получилось {elapsed:?}");
}

#[tokio::test]
async fn wait_in_tasks_runs_tasks_simultaneously() {
    let delays: Vec<Duration> = (1..=100).map(|_| Duration::from_millis(30)).collect();
    let start = Instant::now();

    let elapsed = wait_in_tasks(delays).await;

    assert!(elapsed >= Duration::from_millis(25));
    assert!(elapsed < Duration::from_millis(1_000), "получилось {elapsed:?}");
    assert!(start.elapsed() < Duration::from_millis(1_000));
}

#[tokio::test]
async fn ping_all_asks_every_site_at_once() {
    let sites: Vec<String> = (0..40).map(|index| format!("site-{index:03}")).collect();
    let start = Instant::now();

    assert_eq!(ping_all(sites).await, 40);

    assert!(start.elapsed() < Duration::from_millis(300), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn ping_all_handles_no_sites() {
    assert_eq!(ping_all(Vec::new()).await, 0);
}

#[tokio::test]
async fn warm_up_awaits_each_site_in_turn() {
    let sites = ["a", "b", "c", "d", "e"];
    let start = Instant::now();

    assert_eq!(warm_up(&sites, Duration::from_millis(20)).await, 5);

    assert!(start.elapsed() >= Duration::from_millis(95));
}

#[tokio::test]
async fn warm_up_handles_no_sites() {
    assert_eq!(warm_up(&[], Duration::from_millis(5)).await, 0);
}

#[tokio::test]
async fn in_waves_runs_waves_one_after_another() {
    let start = Instant::now();

    assert_eq!(in_waves(200, Duration::from_millis(10), 3).await, 600);

    assert!(start.elapsed() >= Duration::from_millis(25));
    assert!(start.elapsed() < Duration::from_millis(500), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn in_waves_counts_every_task() {
    assert_eq!(in_waves(5, Duration::from_millis(1), 4).await, 20);
    assert_eq!(in_waves(5, Duration::from_millis(1), 0).await, 0);
}
