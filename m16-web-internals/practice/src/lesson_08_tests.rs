//! Тесты к задачам урока 16.8.

use std::time::Duration;
use std::collections::VecDeque;

use super::*;

fn sample() -> Vec<u64> {
    (1..=100u64).collect()
}

#[test]
fn percentile_reads_the_middle_and_the_tail() {
    let sorted = sample();
    assert_eq!(percentile(&sorted, 50), Some(51));
    assert_eq!(percentile(&sorted, 99), Some(100));
    assert_eq!(percentile(&sorted, 0), Some(1));
}

#[test]
fn percentile_copes_with_short_lists() {
    assert_eq!(percentile(&[7], 50), Some(7));
    assert_eq!(percentile(&[7], 99), Some(7));
    assert_eq!(percentile(&[], 50), None);
}

#[test]
fn bucket_spends_then_refills() {
    let mut bucket = TokenBucket::new(10, 5);
    for _ in 0..10 {
        assert!(take(&mut bucket), "в ведре был запас");
    }
    assert!(!take(&mut bucket), "ведро пусто");
    std::thread::sleep(Duration::from_millis(250));
    assert!(take(&mut bucket), "за четверть секунды пришёл токен");
}

#[test]
fn bucket_is_capped_by_capacity() {
    let mut bucket = TokenBucket::new(2, 5);
    std::thread::sleep(Duration::from_millis(600));
    assert!(take(&mut bucket));
    assert!(take(&mut bucket));
    assert!(!take(&mut bucket), "выше ёмкости не накопится");
}

#[test]
fn bounded_queue_drops_the_oldest() {
    let mut queue = VecDeque::new();
    push_bounded(&mut queue, String::from("а"), 2);
    push_bounded(&mut queue, String::from("б"), 2);
    push_bounded(&mut queue, String::from("в"), 2);
    let items: Vec<&String> = queue.iter().collect();
    assert_eq!(items, ["б", "в"]);
}

#[test]
fn bounded_queue_handles_small_limits() {
    let mut queue = VecDeque::new();
    push_bounded(&mut queue, String::from("а"), 0);
    assert!(queue.is_empty());
    push_bounded(&mut queue, String::from("а"), 3);
    let items: Vec<&String> = queue.iter().collect();
    assert_eq!(items, ["а"]);
}

#[test]
fn chunk_plan_splits_evenly_and_exactly() {
    assert_eq!(chunk_plan(1024, 256), [256, 256, 256, 256]);
    assert_eq!(chunk_plan(1000, 256), [256, 256, 256, 232]);
    assert_eq!(chunk_plan(256, 256), [256]);
}

#[test]
fn chunk_plan_has_guards() {
    assert_eq!(chunk_plan(0, 256), Vec::new());
    assert_eq!(chunk_plan(1000, 0), Vec::new());
}

#[test]
fn overload_policy_prefers_active_slots() {
    assert_eq!(decide_under_load(3, 4, 0, 2), OverloadDecision::Accept);
    assert_eq!(decide_under_load(0, 4, 2, 2), OverloadDecision::Accept);
}

#[test]
fn overload_policy_queues_then_rejects() {
    assert_eq!(decide_under_load(4, 4, 1, 2), OverloadDecision::Queue);
    assert_eq!(decide_under_load(4, 4, 2, 2), OverloadDecision::Reject);
}
