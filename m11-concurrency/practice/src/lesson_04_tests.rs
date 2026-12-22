//! Тесты к задачам урока 11.4: мьютексы, `RwLock` и отравление.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::*;

#[test]
fn counter_starts_at_zero() {
    let counter = Counter::new();
    assert_eq!(counter.get(), 0);

    counter.click();
    counter.click();

    assert_eq!(counter.get(), 2);
}

#[test]
fn counter_counts_every_click() {
    let counter = Arc::new(Counter::new());

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..250 {
                    counter.click();
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(counter.get(), 2000);
}

#[test]
fn queue_serves_in_order() {
    let queue = Queue::new();
    assert!(queue.is_empty());
    assert_eq!(queue.pop(), None);

    for letter in ["a", "b", "c"] {
        queue.push(String::from(letter));
    }

    assert_eq!(queue.len(), 3);
    assert!(!queue.is_empty());
    assert_eq!(queue.pop(), Some(String::from("a")));
    assert_eq!(queue.pop(), Some(String::from("b")));
    assert_eq!(queue.len(), 1);
}

#[test]
fn glossary_translates_known_terms() {
    let glossary = Glossary::new();
    assert_eq!(glossary.lookup("кот"), None);

    glossary.insert("кот", "cat");

    assert_eq!(glossary.lookup("кот"), Some(String::from("cat")));
    assert_eq!(glossary.lookup("пёс"), None);
}

#[test]
fn define_fills_in_missing_terms() {
    let glossary = Glossary::new();

    assert_eq!(glossary.define("кот"), "(нет перевода)");
    assert_eq!(glossary.lookup("кот"), Some(String::from("(нет перевода)")));

    glossary.insert("кот", "cat");

    assert_eq!(glossary.define("кот"), "cat");
}

#[test]
fn glossary_is_read_by_many_threads() {
    let glossary = Arc::new(Glossary::new());
    for number in 0..20 {
        glossary.insert(&format!("термин {number}"), &format!("перевод {number}"));
    }

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let glossary = Arc::clone(&glossary);
            thread::spawn(move || {
                (0..20)
                    .filter(|number| glossary.lookup(&format!("термин {number}")).is_some())
                    .count()
            })
        })
        .collect();

    for handle in handles {
        assert_eq!(handle.join().unwrap(), 20);
    }
}

#[test]
fn healthy_mutex_is_reported_healthy() {
    let mutex = Mutex::new(vec![1, 2]);

    assert!(is_healthy(&mutex));
    assert_eq!(len_after_failure(&mutex), 2);
}

#[test]
fn poisoned_mutex_still_has_the_data() {
    let mutex = Arc::new(Mutex::new(vec![String::from("до сбоя")]));

    let breaker = {
        let mutex = Arc::clone(&mutex);
        thread::spawn(move || {
            let mut items = mutex.lock().unwrap();
            items.push(String::from("в момент сбоя"));
            panic!("сбой под блокировкой");
        })
    };

    assert!(breaker.join().is_err());
    assert!(!is_healthy(&mutex));
    assert_eq!(len_after_failure(&mutex), 2);
}

#[test]
fn parallel_filter_keeps_long_texts() {
    let texts = vec![
        String::from("кот"),
        String::from("бегемот"),
        String::from("тигр"),
        String::from("лев"),
    ];

    assert_eq!(parallel_filter(texts, 4), ["бегемот", "тигр"]);
    assert!(parallel_filter(Vec::new(), 1).is_empty());
}

#[test]
fn parallel_filter_runs_in_parallel() {
    let texts: Vec<String> = (0..5).map(|number| format!("текст {number}")).collect();
    let started = Instant::now();

    let kept = parallel_filter(texts, 1);

    assert_eq!(kept.len(), 5);
    assert!(started.elapsed() < Duration::from_millis(120));
}
