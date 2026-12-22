//! Тесты к задачам урока 12.4: таймауты, гонки таймеров и интервалы.

use std::time::{Duration, Instant};

use super::*;

#[tokio::test]
async fn answer_or_none_returns_the_delay_in_time() {
    let answer = answer_or_none(Duration::from_millis(10), Duration::from_millis(200)).await;

    assert_eq!(answer, Some(10));
}

#[tokio::test]
async fn answer_or_none_gives_up_after_the_limit() {
    let start = Instant::now();
    let answer = answer_or_none(Duration::from_millis(2_000), Duration::from_millis(30)).await;

    assert_eq!(answer, None);
    assert!(start.elapsed() < Duration::from_millis(500), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn first_ready_names_the_faster_timer() {
    let right = first_ready(Duration::from_millis(80), Duration::from_millis(20)).await;
    let left = first_ready(Duration::from_millis(20), Duration::from_millis(80)).await;

    assert_eq!(right, "правая");
    assert_eq!(left, "левая");
}

#[tokio::test]
async fn ticks_before_counts_whole_periods() {
    let start = Instant::now();

    let ticks = ticks_before(Duration::from_millis(30), Duration::from_millis(100)).await;

    assert_eq!(ticks, 3);
    assert!(start.elapsed() >= Duration::from_millis(95));
    assert!(start.elapsed() < Duration::from_millis(400), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn ticks_before_stops_at_once_without_time() {
    assert_eq!(
        ticks_before(Duration::from_millis(20), Duration::ZERO).await,
        0
    );
}

#[tokio::test]
async fn responses_in_time_counts_the_fast_ones() {
    let delays = [500, 10, 500, 10].map(Duration::from_millis);

    assert_eq!(
        responses_in_time(delays.to_vec(), Duration::from_millis(50)).await,
        2
    );
}

#[tokio::test]
async fn responses_in_time_handles_no_requests() {
    assert_eq!(
        responses_in_time(Vec::new(), Duration::from_millis(50)).await,
        0
    );
}

#[tokio::test]
async fn steady_ticks_waits_for_every_period() {
    let start = Instant::now();

    let elapsed = steady_ticks(Duration::from_millis(20), 3).await;

    assert!(elapsed >= Duration::from_millis(58), "получилось {elapsed:?}");
    assert!(start.elapsed() < Duration::from_millis(300), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn steady_ticks_skips_the_instant_tick() {
    let elapsed = steady_ticks(Duration::from_millis(10), 1).await;

    assert!(elapsed >= Duration::from_millis(8), "получилось {elapsed:?}");
}
