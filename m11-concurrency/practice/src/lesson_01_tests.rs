//! Тесты к задачам урока 11.1: результаты, их порядок и отдельные потоки.

use std::thread::ThreadId;
use std::time::Duration;

use super::*;

#[test]
fn in_thread_returns_the_result() {
    assert_eq!(in_thread(|| 2 + 2), 4);
}

#[test]
fn in_thread_runs_in_another_thread() {
    let outer = std::thread::current().id();
    let inner = in_thread(|| std::thread::current().id());

    assert_ne!(inner, outer);
}

#[test]
#[should_panic]
fn in_thread_does_not_hide_a_panic() {
    in_thread(|| -> () { panic!("дело плохо") });
}

#[test]
fn run_all_keeps_the_order_of_jobs() {
    let jobs: Vec<Box<dyn FnOnce() -> u8 + Send>> = vec![
        Box::new(|| {
            std::thread::sleep(Duration::from_millis(40));
            1
        }),
        Box::new(|| 2),
        Box::new(|| {
            std::thread::sleep(Duration::from_millis(80));
            3
        }),
    ];

    assert_eq!(run_all(jobs), [1, 2, 3]);
    assert!(run_all(Vec::<Box<dyn FnOnce() + Send>>::new()).is_empty());
}

#[test]
fn run_all_uses_a_thread_per_job() {
    let outer = std::thread::current().id();
    let make_job =
        || Box::new(|| std::thread::current().id()) as Box<dyn FnOnce() -> ThreadId + Send>;

    let ids = run_all(vec![make_job(), make_job(), make_job()]);

    assert_eq!(ids.len(), 3);
    for id in &ids {
        assert_ne!(*id, outer);
    }
    assert_ne!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
    assert_ne!(ids[0], ids[2]);
}

#[test]
fn count_words_counts_each_text() {
    let texts = vec![
        String::from("два слова"),
        String::new(),
        String::from("три слова тут"),
    ];

    assert_eq!(count_words(texts), [2, 0, 3]);
}

#[test]
fn count_words_keeps_the_order_of_texts() {
    let texts: Vec<String> = (0..12).map(|index| "слово ".repeat(index)).collect();
    let expected: Vec<usize> = (0..12).collect();

    assert_eq!(count_words(texts), expected);
}

#[test]
fn sum_in_two_halves_adds_everything() {
    let numbers: Vec<u64> = (1..=1_000_000).collect();

    assert_eq!(sum_in_two_halves(numbers), 500_000_500_000);
}

#[test]
fn sum_in_two_halves_handles_short_vectors() {
    assert_eq!(sum_in_two_halves(Vec::new()), 0);
    assert_eq!(sum_in_two_halves(vec![7]), 7);
    assert_eq!(sum_in_two_halves(vec![1, 2, 4]), 7);
}

#[test]
fn parallel_map_applies_the_function_to_every_item() {
    assert_eq!(parallel_map(vec![1, 2, 3], |n| n * 10), [10, 20, 30]);
    assert!(parallel_map(Vec::<u8>::new(), |n| n + 1).is_empty());
}

#[test]
fn parallel_map_shares_the_function_between_threads() {
    let factor = 3;
    let products = parallel_map(vec![1, 2, 3, 4, 5], move |n| n * factor);

    assert_eq!(products, [3, 6, 9, 12, 15]);
}

#[test]
fn parallel_map_runs_in_separate_threads() {
    let outer = std::thread::current().id();
    let ids = parallel_map(vec![0; 3], |_| std::thread::current().id());

    assert_eq!(ids.len(), 3);
    for id in &ids {
        assert_ne!(*id, outer);
    }
}
