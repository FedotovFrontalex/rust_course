//! Тесты к практическим задачам экзамена по модулю 6.

use super::*;

fn strings_from(texts: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for text in texts {
        result.push(String::from(*text));
    }
    result
}

#[test]
fn make_check_returns_reusable_closure() {
    let check = make_check(4);
    assert!(check("пёсик"));
    assert!(!check("кот"));
    assert!(check("пёсик"));
}

#[test]
fn count_valid_counts_words_passing_check() {
    let words = strings_from(&["кот", "пёсик", "бык"]);
    assert_eq!(count_valid(&words, make_check(4)), 1);
    assert_eq!(count_valid(&words, make_check(0)), 3);
    assert_eq!(count_valid(&words, |word| word.starts_with('б')), 1);
}

#[test]
fn parse_scores_extracts_numbers() {
    let lines = strings_from(&["Анна:80", "Борис: 95", "Вера:—", "Глеб", "Даша:семь"]);
    assert_eq!(parse_scores(&lines), vec![80, 95]);
}

#[test]
fn total_score_sums_numbers() {
    let lines = strings_from(&["Анна:80", "Борис: 95", "Вера:—", "Глеб:70"]);
    assert_eq!(total_score(&lines), 245);
    assert_eq!(total_score(&[]), 0);
}

#[test]
fn average_score_handles_missing_numbers() {
    let lines = strings_from(&["Анна:80", "Борис: 95", "Вера:—"]);
    let average = average_score(&lines).expect("числа есть");
    assert!((average - 87.5).abs() < 0.001);
    let words = strings_from(&["Вера:—"]);
    assert_eq!(average_score(&words), None);
}

#[test]
fn peaks_keep_running_maximum() {
    let peaks: Vec<i32> = Peaks::new(&[3, 1, 4, 2]).collect();
    assert_eq!(peaks, vec![3, 3, 4, 4]);
}

#[test]
fn peaks_handle_empty_and_descending_values() {
    assert!(Peaks::new(&[]).next().is_none());
    let peaks: Vec<i32> = Peaks::new(&[5, 4, 3]).collect();
    assert_eq!(peaks, vec![5, 5, 5]);
}
