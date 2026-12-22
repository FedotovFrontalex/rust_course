//! Интеграционные тесты `MiniVec` через открытый интерфейс.
//!
//! Кроме `cargo test`, их нужно прогнать через Miri — интерпретатор проверит
//! каждое обращение к памяти: `cargo +nightly miri test`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use minivec::{IntoIter, MiniVec};

fn require_send<T: Send>() {}
fn require_sync<T: Sync>() {}

#[test]
fn new_vec_is_empty_and_has_no_capacity() {
    let vec: MiniVec<i32> = MiniVec::new();

    assert!(vec.is_empty());
    assert_eq!(vec.len(), 0);
    assert_eq!(vec.capacity(), 0);
    assert_eq!(format!("{vec:?}"), "[]");
}

#[test]
fn push_and_pop_behave_like_a_stack() {
    let mut vec = MiniVec::new();

    assert_eq!(vec.pop(), None);
    vec.push(1);
    vec.push(2);

    assert_eq!(vec.len(), 2);
    assert_eq!(vec.pop(), Some(2));
    assert_eq!(vec.pop(), Some(1));
    assert_eq!(vec.pop(), None);
}

#[test]
fn push_grows_the_storage() {
    let mut vec = MiniVec::with_capacity(2);

    for value in 0..100 {
        vec.push(value);
        assert_eq!(vec.len(), value as usize + 1);
    }

    assert_eq!(vec.capacity(), 128);
    assert_eq!(vec[99], 99);
}

#[test]
fn elements_are_available_as_a_slice() {
    let mut vec: MiniVec<&str> = MiniVec::new();
    vec.push("uno");
    vec.push("dos");

    assert_eq!(vec.as_slice(), &["uno", "dos"][..]);

    vec.as_mut_slice()[1] = "dos dos";

    assert_eq!(vec[1], "dos dos");
}

#[test]
fn insert_and_remove_shift_the_tail() {
    let mut vec: MiniVec<i32> = (0..5).collect();

    vec.insert(2, 99);
    assert_eq!(vec.as_slice(), &[0, 1, 99, 2, 3, 4][..]);

    assert_eq!(vec.remove(2), 99);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3, 4][..]);

    vec.insert(5, 50);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3, 4, 50][..]);

    assert_eq!(vec.remove(5), 50);
    assert_eq!(vec.remove(0), 0);
    assert_eq!(vec.as_slice(), &[1, 2, 3, 4][..]);
}

#[test]
fn insert_into_a_full_vec_grows_it_first() {
    let mut vec: MiniVec<i32> = MiniVec::with_capacity(2);

    vec.push(1);
    vec.push(2);
    vec.insert(0, 0);

    assert_eq!(vec.as_slice(), &[0, 1, 2][..]);
}

#[test]
#[should_panic(expected = "вне массива")]
fn insert_past_the_end_panics() {
    let mut vec: MiniVec<i32> = MiniVec::new();

    vec.insert(1, 1);
}

#[test]
#[should_panic(expected = "вне массива")]
fn remove_from_an_empty_vec_panics() {
    let mut vec: MiniVec<i32> = MiniVec::new();

    vec.remove(0);
}

#[test]
fn truncate_and_clear_drop_the_tail() {
    let mut vec: MiniVec<i32> = (0..10).collect();

    vec.truncate(4);
    assert_eq!(vec.as_slice(), &[0, 1, 2, 3][..]);

    vec.clear();
    assert!(vec.is_empty());
    assert_eq!(vec.capacity(), 16);
}

#[test]
fn clone_is_independent() {
    let mut vec: MiniVec<String> = MiniVec::new();
    vec.push("uno".to_owned());

    let mut copy = vec.clone();
    copy.push("dos".to_owned());

    assert_eq!(vec.len(), 1);
    assert_eq!(copy.len(), 2);
    assert_eq!(vec.as_slice(), &["uno".to_owned()][..]);
}

#[test]
fn elements_are_dropped_exactly_once() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Counter;

    impl Drop for Counter {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    let mut vec: MiniVec<Counter> = MiniVec::new();

    for _ in 0..10 {
        vec.push(Counter);
    }

    vec.pop();
    vec.remove(0);
    drop(vec);

    assert_eq!(DROPS.load(Ordering::SeqCst), 10);
}

#[test]
fn into_iter_yields_every_element_once() {
    let vec: MiniVec<i32> = (0..5).collect();
    let collected: Vec<i32> = vec.into_iter().collect();

    assert_eq!(collected, (0..5).collect::<Vec<i32>>());
}

#[test]
fn into_iter_can_be_partially_consumed() {
    let mut iter: IntoIter<i32> = (0..5).collect::<MiniVec<i32>>().into_iter();

    assert_eq!(iter.as_slice(), &[0, 1, 2, 3, 4][..]);
    assert_eq!(iter.next(), Some(0));
    assert_eq!(iter.as_slice(), &[1, 2, 3, 4][..]);
    assert_eq!(iter.len(), 4);
    assert_eq!(format!("{iter:?}"), "[1, 2, 3, 4]");
}

#[test]
fn behaviour_matches_std_vec() {
    let mut mine: MiniVec<i32> = MiniVec::new();
    let mut reference: Vec<i32> = Vec::new();
    let mut state = 42u64;

    for step in 0..2_000 {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);

        match (state >> 33) % 4 {
            0 | 1 => {
                mine.push(step as i32);
                reference.push(step as i32);
            }
            2 => {
                assert_eq!(mine.pop(), reference.pop());
            }
            _ => {
                if mine.is_empty() {
                    continue;
                }

                let index = (state >> 20) as usize % mine.len();

                assert_eq!(mine.remove(index), reference.remove(index));
            }
        }

        assert_eq!(mine.as_slice(), reference.as_slice());
    }
}

#[test]
fn vec_is_send_and_sync_when_the_element_is() {
    require_send::<MiniVec<i32>>();
    require_sync::<MiniVec<i32>>();
    require_send::<IntoIter<String>>();

    let vec: MiniVec<String> = (0..3).map(|number| number.to_string()).collect();

    let handle = thread::spawn(move || vec.into_iter().count());

    assert_eq!(handle.join().expect("поток не паниковал"), 3);
}
