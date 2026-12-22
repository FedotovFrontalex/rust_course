//! Тесты к практическим задачам экзамена по Модулю 11.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use super::*;

#[test]
fn progress_counts_steps_from_many_threads() {
    let progress = Arc::new(Progress::new(100));

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let progress = Arc::clone(&progress);
            thread::spawn(move || {
                for _ in 0..25 {
                    progress.advance();
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(progress.percent(), 100);
}

#[test]
fn progress_never_passes_the_total() {
    let progress = Progress::new(3);
    for _ in 0..10 {
        progress.advance();
    }

    assert_eq!(progress.percent(), 100);
}

#[test]
fn progress_rounds_down_and_handles_zero() {
    let progress = Progress::new(7);
    assert_eq!(progress.percent(), 0);

    for _ in 0..3 {
        progress.advance();
    }

    assert_eq!(progress.percent(), 42);
    assert_eq!(Progress::new(0).percent(), 0);
}

#[test]
fn echo_bounded_keeps_the_order() {
    let texts = vec![
        String::from("кот"),
        String::from("пёс"),
        String::from("тигр"),
    ];

    assert_eq!(echo_bounded(texts.clone(), 1), ["КОТ", "ПЁС", "ТИГР"]);
    assert_eq!(echo_bounded(texts.clone(), 2), ["КОТ", "ПЁС", "ТИГР"]);
    assert_eq!(echo_bounded(texts, 5), ["КОТ", "ПЁС", "ТИГР"]);
    assert!(echo_bounded(Vec::new(), 1).is_empty());
}

#[test]
fn cache_computes_a_missing_value_once() {
    let cache = Cache::new();
    let calls = Cell::new(0);
    let make = || {
        calls.set(calls.get() + 1);
        String::from("перевод")
    };

    assert!(cache.is_empty());
    assert_eq!(cache.get_or_insert_with("кот", make), "перевод");
    assert_eq!(cache.get_or_insert_with("кот", make), "перевод");
    assert!(!cache.is_empty());

    assert_eq!(calls.get(), 1);
}

#[test]
fn cache_computes_once_under_contention() {
    let cache = Arc::new(Cache::new());
    let computations = Arc::new(AtomicUsize::new(0));

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let cache = Arc::clone(&cache);
            let computations = Arc::clone(&computations);
            thread::spawn(move || {
                cache.get_or_insert_with("кот", || {
                    computations.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(20));
                    String::from("cat")
                })
            })
        })
        .collect();

    let values: Vec<String> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();

    assert!(values.iter().all(|value| value == "cat"));
    assert_eq!(computations.load(Ordering::SeqCst), 1);
    assert!(!cache.is_empty());
}
