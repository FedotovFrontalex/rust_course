//! Тесты к задачам урока 11.5: счётчики, защёлка, флаг и слоты.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

use super::*;

#[test]
fn hits_add_amounts() {
    let hits = Hits::new();
    assert_eq!(hits.get(), 0);

    hits.add(5);
    hits.add(7);

    assert_eq!(hits.get(), 12);
}

#[test]
fn hits_add_up_from_many_threads() {
    let hits = Arc::new(Hits::new());

    let handles: Vec<_> = (0..6)
        .map(|_| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || {
                for _ in 0..200 {
                    hits.add(1);
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(hits.get(), 1200);
}

#[test]
fn limited_never_passes_the_cap() {
    let limited = Limited::new(3);

    assert_eq!(
        [limited.increase(), limited.increase(), limited.increase()],
        [1, 2, 3]
    );
    assert_eq!([limited.increase(), limited.increase()], [3, 3]);
    assert_eq!(limited.get(), 3);
}

#[test]
fn limited_with_zero_cap_stays_at_zero() {
    let limited = Limited::new(0);

    assert_eq!(limited.increase(), 0);
    assert_eq!(limited.increase(), 0);
    assert_eq!(limited.get(), 0);
}

#[test]
fn latch_trips_once() {
    let latch = Latch::new();

    assert!(latch.trip());
    assert!(!latch.trip());
}

#[test]
fn latch_trips_once_under_contention() {
    let latch = Arc::new(Latch::new());
    let (sender, receiver) = mpsc::channel();

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let latch = Arc::clone(&latch);
            let sender = sender.clone();
            thread::spawn(move || {
                for _ in 0..25 {
                    sender.send(latch.trip()).unwrap();
                }
            })
        })
        .collect();

    drop(sender);
    let trips = receiver.iter().filter(|tripped| *tripped).count();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(trips, 1);
}

#[test]
fn run_until_stopped_counts_ticks() {
    let stop = Arc::new(AtomicBool::new(false));

    let stopper = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || stop_after(&stop, Duration::from_millis(55)))
    };

    let started = Instant::now();
    let ticks = run_until_stopped(&stop, Duration::from_millis(10));

    stopper.join().unwrap();
    assert!(stop.load(Ordering::Relaxed));
    assert!((2..=9).contains(&ticks), "остановлен через {ticks} шагов");
    assert!(started.elapsed() >= Duration::from_millis(50));
}

#[test]
fn slots_limit_the_number_of_users() {
    let slots = Slots::new(2);

    assert_eq!(slots.available(), 2);
    assert!(slots.acquire());
    assert!(slots.acquire());
    assert!(!slots.acquire());
    assert_eq!(slots.available(), 0);

    slots.release();

    assert_eq!(slots.available(), 1);
    assert!(slots.acquire());
}

#[test]
fn slots_return_to_capacity_after_contention() {
    let slots = Arc::new(Slots::new(3));

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let slots = Arc::clone(&slots);
            thread::spawn(move || {
                for _ in 0..50 {
                    if slots.acquire() {
                        thread::sleep(Duration::from_millis(1));
                        slots.release();
                    } else {
                        thread::yield_now();
                    }
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(slots.available(), 3);
}
