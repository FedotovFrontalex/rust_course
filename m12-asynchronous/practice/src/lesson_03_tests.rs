//! Тесты к задачам урока 12.3: рантайм, задачи, наборы задач и асинхронный ввод-вывод.

use std::time::{Duration, Instant};

use super::*;

#[test]
fn ping_count_asks_every_site() {
    let sites: Vec<String> = (0..40).map(|index| format!("site-{index:03}")).collect();
    let start = Instant::now();

    assert_eq!(ping_count(sites), 40);

    assert!(start.elapsed() < Duration::from_millis(300), "получилось {:?}", start.elapsed());
}

#[test]
fn ping_count_handles_no_sites() {
    assert_eq!(ping_count(Vec::new()), 0);
}

#[tokio::test]
async fn run_job_returns_the_result_of_a_healthy_task() {
    assert_eq!(run_job(7).await, Ok("код 7 обработан".to_string()));
}

#[tokio::test]
async fn run_job_reports_a_panic() {
    assert_eq!(run_job(0).await, Err("задача паниковала".to_string()));
}

#[tokio::test]
async fn run_job_reports_a_cancellation() {
    assert_eq!(run_job(-1).await, Err("задача отменена".to_string()));
}

#[tokio::test]
async fn double_all_doubles_every_value() {
    assert_eq!(double_all(vec![30, 10, 20]).await, vec![20, 40, 60]);
    assert_eq!(double_all(Vec::new()).await, Vec::<u64>::new());
}

#[tokio::test]
async fn double_all_runs_tasks_at_once() {
    let values: Vec<u64> = (1..=50).collect();
    let start = Instant::now();

    let doubled = double_all(values).await;

    assert_eq!(doubled.len(), 50);
    assert_eq!(doubled[0], 2);
    assert!(start.elapsed() < Duration::from_millis(400), "получилось {:?}", start.elapsed());
}

#[tokio::test]
async fn sum_of_squares_adds_every_part() {
    assert_eq!(sum_of_squares(vec![5, 10]).await, 440);
    assert_eq!(sum_of_squares(vec![]).await, 0);
}

#[tokio::test]
async fn sum_of_squares_handles_a_large_part() {
    assert_eq!(sum_of_squares(vec![100_000]).await, 333_338_333_350_000);
}

#[tokio::test]
async fn echo_round_trip_returns_the_message() {
    let echoed = echo_round_trip("привет по сети").await.expect("соединение прошло");

    assert_eq!(echoed, "привет по сети");
}

#[tokio::test]
async fn echo_round_trip_handles_an_empty_message() {
    let echoed = echo_round_trip("").await.expect("соединение прошло");

    assert_eq!(echoed, "");
}
