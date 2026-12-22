//! Тесты к задачам урока 11.6: одноразовые и ленивые значения,
//! потоковые переменные, барьер и очередь с ожиданием.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::*;

#[test]
fn settings_are_loaded_once() {
    let first = load_settings("a = 1\nb = 2");
    assert_eq!(first.len(), 2);
    assert_eq!(first.get("a").unwrap(), "1");

    let again = load_settings("c = 3");

    assert_eq!(again.len(), 2);
    assert!(std::ptr::eq(first, again));
}

#[test]
fn small_primes_go_up_to_97() {
    let primes = small_primes();

    assert_eq!(primes.len(), 25);
    assert_eq!(&primes[..4], &[2, 3, 5, 7]);
    assert_eq!(primes[24], 97);
}

#[test]
fn calls_are_counted_per_thread() {
    let before = calls_here();

    assert_eq!(note_call(), before + 1);
    assert_eq!(calls_here(), before + 1);
}

#[test]
fn a_new_thread_starts_from_zero() {
    let counts = thread::spawn(|| [calls_here(), note_call(), note_call()]).join().unwrap();

    assert_eq!(counts, [0, 1, 2]);
}

#[test]
fn exactly_one_thread_is_the_leader() {
    assert_eq!(start_together(1), 1);
    assert_eq!(start_together(4), 1);
    assert_eq!(start_together(8), 1);
}

#[test]
fn waiting_queue_hands_items_over() {
    let queue = Arc::new(WaitingQueue::new());

    let producer = {
        let queue = Arc::clone(&queue);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            queue.push(String::from("заказ"));
        })
    };

    let started = Instant::now();
    let item = queue.pop_waiting(Duration::from_secs(1));

    assert_eq!(item.as_deref(), Some("заказ"));
    assert!(started.elapsed() >= Duration::from_millis(25));
    producer.join().unwrap();
}

#[test]
fn waiting_queue_gives_up_after_the_timeout() {
    let queue = WaitingQueue::<u8>::new();

    assert!(queue.pop_waiting(Duration::from_millis(40)).is_none());
    assert_eq!(queue.len(), 0);
    assert!(queue.is_empty());
}
