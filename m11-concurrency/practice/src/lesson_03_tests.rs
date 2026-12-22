//! Тесты к задачам урока 11.3: обмен сообщениями между потоками.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::*;

#[test]
fn countdown_counts_down_to_one() {
    assert_eq!(countdown(3), [3, 2, 1]);
    assert_eq!(countdown(1), [1]);
}

#[test]
fn countdown_from_zero_is_empty() {
    assert_eq!(countdown(0), Vec::<u64>::new());
}

#[test]
fn squares_travel_through_a_thread() {
    assert_eq!(squares_via_thread(vec![1, 2, 3, 4]), [1, 4, 9, 16]);
    assert_eq!(squares_via_thread(vec![0, 5]), [0, 25]);
    assert!(squares_via_thread(Vec::new()).is_empty());
}

#[test]
fn total_from_parts_adds_every_part() {
    let parts = vec![
        vec![1, 2, 3],
        vec![10],
        vec![100, 200],
        Vec::new(),
        vec![1000],
    ];

    assert_eq!(total_from_parts(parts), 1316);
}

#[test]
fn total_from_parts_handles_nothing() {
    assert_eq!(total_from_parts(Vec::new()), 0);
}

#[test]
fn latest_skips_stale_values() {
    let (sender, receiver) = mpsc::channel();
    for value in 1..=5u8 {
        sender.send(value).unwrap();
    }

    assert_eq!(latest(&receiver), Some(5));
    assert_eq!(latest(&receiver), None);
}

#[test]
fn latest_returns_a_single_value() {
    let (sender, receiver) = mpsc::channel();
    sender.send(String::from("свежее")).unwrap();

    assert_eq!(latest(&receiver).as_deref(), Some("свежее"));
}

#[test]
fn run_with_pool_returns_results_in_job_order() {
    let jobs: Vec<Box<dyn FnOnce() -> u64 + Send>> = vec![
        Box::new(|| {
            thread::sleep(Duration::from_millis(60));
            10
        }),
        Box::new(|| 20),
        Box::new(|| {
            thread::sleep(Duration::from_millis(30));
            30
        }),
        Box::new(|| 40),
    ];

    assert_eq!(run_with_pool(4, jobs), [10, 20, 30, 40]);
    assert!(run_with_pool(2, Vec::new()).is_empty());
}

#[test]
fn run_with_pool_runs_jobs_in_parallel() {
    let started = Instant::now();
    let pause = || {
        thread::sleep(Duration::from_millis(60));
        0
    };
    let jobs: Vec<Box<dyn FnOnce() -> u64 + Send>> = vec![
        Box::new(pause),
        Box::new(pause),
        Box::new(pause),
        Box::new(pause),
    ];

    assert_eq!(run_with_pool(4, jobs), [0, 0, 0, 0]);
    assert!(started.elapsed() < Duration::from_millis(150));
}
