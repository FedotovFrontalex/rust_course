//! Тесты к задачам урока 12.7: опрос, пробуждение, закрепление и свой исполнитель.

use std::future::ready;
use std::time::{Duration, Instant};

use super::*;

#[tokio::test]
async fn poll_countdown_answers_pending_the_given_number_of_times() {
    assert_eq!(poll_countdown(3).await, 3);
    assert_eq!(poll_countdown(0).await, 0);
}

#[tokio::test]
async fn countdown_answers_pending_the_given_number_of_times() {
    assert_eq!(Countdown::new(4).await, 4);
    assert_eq!(Countdown::new(0).await, 0);
}

#[tokio::test]
async fn delay_waits_for_its_timer() {
    let start = Instant::now();

    Delay::from_millis(30).await;

    assert!(start.elapsed() >= Duration::from_millis(25));
}

#[tokio::test]
async fn delay_timers_run_at_once() {
    let start = Instant::now();

    tokio::join!(Delay::from_millis(30), Delay::from_millis(30));

    assert!(start.elapsed() < Duration::from_millis(80), "получилось {:?}", start.elapsed());
}

#[test]
fn block_on_returns_the_result_of_a_ready_future() {
    assert_eq!(block_on(async { 21 * 2 }), 42);
}

#[test]
fn block_on_polls_again_after_a_wake() {
    assert_eq!(block_on(Countdown::new(3)), 3);
}

#[test]
fn block_on_wakes_up_from_another_thread() {
    let start = Instant::now();

    block_on(Delay::from_millis(30));

    assert!(start.elapsed() >= Duration::from_millis(25));
    assert!(start.elapsed() < Duration::from_millis(2_000));
}

#[tokio::test]
async fn both_waits_for_two_futures() {
    assert_eq!(
        Both::new(Countdown::new(2), Countdown::new(4)).await,
        (2, 4)
    );
    assert_eq!(Both::new(ready(1), Countdown::new(3)).await, (1, 3));
}

#[tokio::test]
async fn both_works_with_ready_futures() {
    assert_eq!(Both::new(ready("да"), ready(7)).await, ("да", 7));
}
