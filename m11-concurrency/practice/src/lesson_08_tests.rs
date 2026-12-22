//! Тесты к задачам урока 11.8: порядок захвата, локальные счётчики,
//! формула Амдала и канал с пределом.

use std::sync::{Arc, Mutex};
use std::thread;

use super::*;

#[test]
fn transfer_moves_money() {
    let from = Account {
        number: 1,
        balance: Mutex::new(100),
    };
    let to = Account {
        number: 2,
        balance: Mutex::new(100),
    };

    transfer(&from, &to, 30);
    transfer(&to, &from, 10);

    assert_eq!(*from.balance.lock().unwrap(), 80);
    assert_eq!(*to.balance.lock().unwrap(), 120);
}

#[test]
fn opposite_transfers_do_not_deadlock() {
    let first = Arc::new(Account {
        number: 1,
        balance: Mutex::new(5000),
    });
    let second = Arc::new(Account {
        number: 2,
        balance: Mutex::new(5000),
    });

    let handles: Vec<_> = (0..4)
        .map(|index| {
            let (from, to) = if index % 2 == 0 {
                (Arc::clone(&first), Arc::clone(&second))
            } else {
                (Arc::clone(&second), Arc::clone(&first))
            };
            thread::spawn(move || {
                for _ in 0..1000 {
                    transfer(&from, &to, 1);
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(*first.balance.lock().unwrap(), 5000);
    assert_eq!(*second.balance.lock().unwrap(), 5000);
}

#[test]
fn lock_pair_returns_both_guards() {
    let left = Mutex::new(1);
    let right = Mutex::new(2);

    let (first, second) = lock_pair(&left, &right);

    assert_eq!([*first, *second].iter().sum::<i32>(), 3);
}

#[test]
fn lock_pair_never_deadlocks() {
    let left = Arc::new(Mutex::new(0u64));
    let right = Arc::new(Mutex::new(0u64));

    let handles: Vec<_> = (0..8)
        .map(|index| {
            let (first, second) = if index % 2 == 0 {
                (Arc::clone(&left), Arc::clone(&right))
            } else {
                (Arc::clone(&right), Arc::clone(&left))
            };
            thread::spawn(move || {
                for _ in 0..200 {
                    let (mut first, mut second) = lock_pair(&first, &second);
                    *first += 1;
                    *second += 1;
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(*left.lock().unwrap() + *right.lock().unwrap(), 3200);
}

#[test]
fn count_occurrences_counts_the_word() {
    let texts = vec![String::from("ананас банан"), String::from("банан банан")];

    assert_eq!(count_occurrences(&texts, "банан"), 3);
    assert_eq!(count_occurrences(&texts, "ананас"), 1);
    assert_eq!(count_occurrences(&texts, "киви"), 0);
    assert_eq!(count_occurrences(&[], "банан"), 0);
}

#[test]
fn amdahl_matches_the_formula() {
    assert!((amdahl(0.0, 4) - 4.0).abs() < 1e-9);
    assert!((amdahl(0.5, 4) - 1.6).abs() < 1e-9);
    assert!((amdahl(1.0, 100) - 1.0).abs() < 1e-9);
}

#[test]
fn squares_bounded_keeps_the_order() {
    assert_eq!(squares_bounded(vec![1, 2, 3, 4]), [1, 4, 9, 16]);
    assert!(squares_bounded(Vec::new()).is_empty());

    let numbers: Vec<u64> = (0..50).collect();
    let expected: Vec<u64> = (0..50).map(|number| number * number).collect();

    assert_eq!(squares_bounded(numbers), expected);
}
