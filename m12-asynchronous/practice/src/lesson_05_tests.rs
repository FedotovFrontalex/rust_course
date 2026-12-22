//! Тесты к задачам урока 12.5: асинхронный мьютекс, каналы и семафор.

use super::*;

#[tokio::test]
async fn shared_counter_counts_every_increment() {
    assert_eq!(shared_counter(4, 25).await, 100);
}

#[tokio::test]
async fn shared_counter_handles_no_work() {
    assert_eq!(shared_counter(0, 10).await, 0);
    assert_eq!(shared_counter(3, 0).await, 0);
}

#[tokio::test]
async fn collect_results_gathers_every_task() {
    let expected: Vec<u64> = (1..=10).map(|index| index * 2).collect();

    assert_eq!(collect_results(10).await, expected);
}

#[tokio::test]
async fn collect_results_handles_no_tasks() {
    assert_eq!(collect_results(0).await, Vec::<u64>::new());
}

#[tokio::test]
async fn ask_worker_returns_the_answer() {
    assert_eq!(ask_worker(21, true).await, Ok(42));
}

#[tokio::test]
async fn ask_worker_reports_a_silent_worker() {
    assert_eq!(
        ask_worker(5, false).await,
        Err("работник не ответил".to_string())
    );
}

#[tokio::test]
async fn fan_out_reaches_every_listener() {
    assert_eq!(fan_out(7, 4).await, 4);
    assert_eq!(fan_out(0, 3).await, 3);
}

#[tokio::test]
async fn fan_out_handles_no_listeners() {
    assert_eq!(fan_out(7, 0).await, 0);
}

#[tokio::test]
async fn limited_jobs_keeps_the_limit() {
    assert_eq!(limited_jobs(20, 3).await, 3);
    assert_eq!(limited_jobs(10, 1).await, 1);
}

#[tokio::test]
async fn limited_jobs_handles_no_jobs() {
    assert_eq!(limited_jobs(0, 2).await, 0);
}
