//! Тесты к практическим задачам экзамена по модулю 2.

use super::*;

#[test]
fn shout_and_count_returns_uppercase_and_length() {
    let result = shout_and_count(String::from("кот"));
    assert_eq!(result.0, "КОТ");
    assert_eq!(result.1, 3);
    assert_eq!(shout_and_count(String::new()), (String::new(), 0));
}

#[test]
fn first_word_with_finds_matching_word() {
    let text = String::from("программа на Rust");
    let word = first_word_with(&text, "про");
    assert_eq!(word, "программа");
    assert_eq!(first_word_with("кот пёс", "слон"), "");
    assert_eq!(first_word_with("", "к"), "");
    assert_eq!(first_word_with("мама мыла раму", "мы"), "мыла");
}

#[test]
fn count_char_counts_exact_characters() {
    assert_eq!(count_char("молоко", 'о'), 3);
    assert_eq!(count_char("Казак", 'к'), 1);
    assert_eq!(count_char("программирование", 'о'), 2);
    assert_eq!(count_char("", 'а'), 0);
}
