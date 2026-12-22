//! Тесты к задачам урока 11.7: параллельные итераторы Rayon.

use super::*;

#[test]
fn total_length_adds_up() {
    let texts = vec![
        String::from("кот"),
        String::from("бегемот"),
        String::from("тигр"),
    ];

    assert_eq!(total_length(&texts), 14);
    assert_eq!(total_length(&[]), 0);
}

#[test]
fn upper_all_keeps_the_order() {
    let words = vec![
        String::from("кот"),
        String::from("пёс"),
        String::from("тигр"),
    ];

    assert_eq!(upper_all(words), ["КОТ", "ПЁС", "ТИГР"]);
    assert!(upper_all(Vec::new()).is_empty());
}

#[test]
fn longest_word_finds_the_longest() {
    let words = ["кот", "бегемот", "тигр"];

    assert_eq!(longest_word(&words), Some("бегемот"));
    assert_eq!(longest_word(&[]), None);
}

#[test]
fn long_lines_count_by_minimum() {
    let text = "кот\nбегемот\nтигр";

    assert_eq!(long_lines(text, 4), 2);
    assert_eq!(long_lines(text, 1), 3);
    assert_eq!(long_lines("", 1), 0);
}

#[test]
fn sort_by_score_puts_the_best_first() {
    let players = vec![
        (String::from("Глеб"), 5),
        (String::from("Вера"), 15),
        (String::from("Аня"), 10),
        (String::from("Борис"), 15),
    ];

    let sorted = sort_by_score(players);
    let names: Vec<&str> = sorted.iter().map(|(name, _)| name.as_str()).collect();

    assert_eq!(names, ["Борис", "Вера", "Аня", "Глеб"]);
    assert_eq!(sorted[0].1, 15);
}
