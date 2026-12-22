//! Тесты к задачам урока 12.9: токены отмены, корректное завершение и виртуальное время.
//!
//! Время в тестах остановлено: паузы в десятки миллисекунд и часы проходят мгновенно.

use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::*;

#[tokio::test(start_paused = true)]
async fn stop_when_cancelled_counts_finished_rounds() {
    let token = CancellationToken::new();
    let task = tokio::spawn(stop_when_cancelled(token.clone()));

    tokio::time::sleep(Duration::from_millis(12)).await;
    token.cancel();

    assert_eq!(task.await.expect("задача не паниковала"), 2);
}

#[tokio::test]
async fn stop_when_cancelled_returns_zero_for_a_cancelled_token() {
    let token = CancellationToken::new();
    token.cancel();

    assert_eq!(stop_when_cancelled(token).await, 0);
}

#[tokio::test(start_paused = true)]
async fn run_steps_stops_before_the_next_step() {
    let token = CancellationToken::new();
    let closed = Arc::new(AtomicBool::new(false));
    let task = tokio::spawn(run_steps(token.clone(), 8, closed.clone()));

    tokio::time::sleep(Duration::from_millis(12)).await;
    token.cancel();

    assert_eq!(task.await.expect("задача не паниковала"), 3);
    assert!(closed.load(Ordering::Relaxed), "ресурс не освобождён");
}

#[tokio::test(start_paused = true)]
async fn run_steps_finishes_without_a_signal() {
    let token = CancellationToken::new();
    let closed = Arc::new(AtomicBool::new(false));

    let done = run_steps(token, 8, closed.clone()).await;

    assert_eq!(done, 8);
    assert!(closed.load(Ordering::Relaxed), "ресурс не освобождён");
}

#[test]
fn stop_one_spares_the_root_and_stops_every_child_later() {
    assert_eq!(stop_one(3, 1), (false, vec![true, true, true]));
}

#[test]
fn stop_one_works_for_the_first_child() {
    assert_eq!(stop_one(2, 0), (false, vec![true, true]));
}

#[tokio::test(start_paused = true)]
async fn spawn_guarded_finishes_while_its_owner_holds_it() {
    let finished = Arc::new(AtomicBool::new(false));
    let task = spawn_guarded(7, finished.clone());

    assert_eq!(task.await.expect("задача не паниковала"), 7);
    assert!(finished.load(Ordering::Relaxed), "задача не дошла до конца");
}

#[tokio::test(start_paused = true)]
async fn spawn_guarded_cancels_the_task_when_dropped() {
    let finished = Arc::new(AtomicBool::new(false));

    drop(spawn_guarded(7, finished.clone()));
    tokio::time::sleep(Duration::from_millis(60)).await;

    assert!(
        !finished.load(Ordering::Relaxed),
        "отменённая задача доработала"
    );
}

#[tokio::test]
async fn drain_within_reads_a_closed_channel_to_the_end() {
    let token = CancellationToken::new();
    let (sender, rx) = mpsc::channel(4);

    sender.send(1).await.expect("приёмник жив");
    sender.send(2).await.expect("приёмник жив");
    drop(sender);

    let values = drain_within(rx, token, Duration::from_secs(60)).await;

    assert_eq!(values, vec![1, 2]);
}

#[tokio::test(start_paused = true)]
async fn drain_within_stops_at_the_signal() {
    let token = CancellationToken::new();
    let (sender, rx) = mpsc::channel(4);
    let canceller = token.clone();

    tokio::spawn(async move {
        sender.send(1).await.expect("приёмник жив");
        tokio::time::sleep(Duration::from_secs(1800)).await;
        sender.send(2).await.expect("приёмник жив");
    });
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(900)).await;
        canceller.cancel();
    });

    let values = drain_within(rx, token, Duration::from_secs(3600)).await;

    assert_eq!(values, vec![1]);
}

#[tokio::test(start_paused = true)]
async fn drain_within_gives_up_at_the_time_limit() {
    let token = CancellationToken::new();
    let (sender, rx) = mpsc::channel(4);

    let values = drain_within(rx, token, Duration::from_secs(3600)).await;

    assert!(values.is_empty());
    drop(sender);
}
