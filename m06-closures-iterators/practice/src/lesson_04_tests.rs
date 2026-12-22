//! Тесты к задачам урока 6.4.

use super::*;

fn strings_from(texts: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for text in texts {
        result.push(String::from(*text));
    }
    result
}

#[test]
fn lengths_measures_each_word() {
    let words = strings_from(&["кот", "пёсик"]);
    assert_eq!(lengths(&words), vec![3, 5]);
}

#[test]
fn lengths_handles_empty_slice() {
    let words: Vec<String> = Vec::new();
    assert_eq!(lengths(&words), Vec::<usize>::new());
}

#[test]
fn evens_keeps_even_values() {
    assert_eq!(evens(&[1, 2, 3, 4, 5, 6]), vec![2, 4, 6]);
    assert_eq!(evens(&[-2, 3]), vec![-2]);
    assert_eq!(evens(&[]), Vec::<i32>::new());
}

#[test]
fn parse_numbers_skips_non_numbers() {
    assert_eq!(parse_numbers("10 кот 20 три 40"), vec![10, 20, 40]);
    assert_eq!(parse_numbers(""), Vec::<i32>::new());
}

#[test]
fn parse_numbers_keeps_signed_numbers() {
    assert_eq!(parse_numbers("-5 и +7"), vec![-5, 7]);
}

#[test]
fn split_all_splits_each_text() {
    let texts = strings_from(&["1,2", "3"]);
    assert_eq!(split_all(&texts, ','), strings_from(&["1", "2", "3"]));
}

#[test]
fn split_all_handles_empty_pieces() {
    let texts = strings_from(&["", "а"]);
    assert_eq!(split_all(&texts, ','), strings_from(&["", "а"]));
}

#[test]
fn lines_with_numbers_matching_lines() {
    let log = "запуск\nошибка: диск\nработа\nошибка: сеть";
    let expected = strings_from(&["2: ошибка: диск", "4: ошибка: сеть"]);
    assert_eq!(lines_with(log, "ошибка"), expected);
}

#[test]
fn lines_with_handles_no_matches() {
    assert_eq!(lines_with("запуск\nработа", "ошибка"), Vec::<String>::new());
    assert_eq!(lines_with("ошибка", "ошибка"), strings_from(&["1: ошибка"]));
}
