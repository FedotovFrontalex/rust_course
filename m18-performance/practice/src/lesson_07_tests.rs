//! Тесты к задачам урока 18.7. «Разбор случая».

use super::*;

#[test]
fn count_prefixed_counts_words() {
    let text = "task_1 task_2 неважно";
    assert_eq!(count_prefixed(text, "task_"), 2);
}

#[test]
fn fast_version_counts_the_same() {
    let text = "task_1 task_2 неважно";
    assert_eq!(count_prefixed_fast(text, "task_"), 2);
}

#[test]
fn count_unique_counts_distinct_words() {
    assert_eq!(count_unique("а б в а б"), 3);
    assert_eq!(count_unique(""), 0);
}

#[test]
fn both_versions_agree_on_generated_text() {
    let text: String = (0..100)
        .map(|i| {
            if i % 2 == 0 {
                format!("task_{i}")
            } else {
                format!("слово{i}")
            }
        })
        .collect::<Vec<String>>()
        .join(" ");
    assert!(same_results(&text, "task_"));
}

#[test]
fn longest_prefixed_finds_longest_word() {
    let text = "task_a short task_longer task_b";
    assert_eq!(longest_prefixed(text, "task_"), Some("task_longer"));
    assert_eq!(longest_prefixed(text, "нет"), None);
}
