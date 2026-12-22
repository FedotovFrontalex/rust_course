//! Тесты к задачам урока 3.3.

use super::*;

#[test]
fn mark_from_score_uses_thresholds() {
    assert_eq!(mark_from_score(95), Mark::Excellent(95));
    assert_eq!(mark_from_score(100), Mark::Excellent(100));
    assert_eq!(mark_from_score(94), Mark::Good);
    assert_eq!(mark_from_score(75), Mark::Good);
    assert_eq!(mark_from_score(60), Mark::Satisfactory);
    assert_eq!(mark_from_score(59), Mark::Fail(String::from("Пересдать")));
}

#[test]
fn max_of_returns_none_for_empty_slice() {
    assert_eq!(max_of(&[3, 9, 1]), Some(9));
    assert_eq!(max_of(&[-5, -2, -9]), Some(-2));
    assert_eq!(max_of(&[7]), Some(7));
    assert_eq!(max_of(&[]), None);
}

#[test]
fn hours_of_checks_day_number() {
    assert_eq!(hours_of(0), Some(8));
    assert_eq!(hours_of(5), Some(0));
    assert_eq!(hours_of(7), None);
    assert_eq!(hours_of(100), None);
}

#[test]
fn count_excellent_counts_marks_with_score() {
    let marks = [
        Mark::Excellent(95),
        Mark::Good,
        Mark::Excellent(95),
        Mark::Excellent(100),
    ];
    assert_eq!(count_excellent(&marks, 95), 2);
    assert_eq!(count_excellent(&marks, 100), 1);
    assert_eq!(count_excellent(&marks, 60), 0);
}

#[test]
fn find_word_returns_position_of_first_match() {
    assert_eq!(find_word("кот пёс кит", "кит"), Some(3));
    assert_eq!(find_word("кот кот", "кот"), Some(1));
    assert_eq!(find_word("кот", "слон"), None);
    assert_eq!(find_word("", "кот"), None);
}
