//! Тесты к задачам урока 6.1.

use super::*;

fn words_from(texts: &[&str]) -> Vec<String> {
    let mut words = Vec::new();
    for text in texts {
        words.push(String::from(*text));
    }
    words
}

#[test]
fn scaled_multiplies_every_element() {
    assert_eq!(scaled(&[1, 2, 3], 3), vec![3, 6, 9]);
    assert_eq!(scaled(&[5, -2], 1), vec![5, -2]);
}

#[test]
fn scaled_handles_empty_slice() {
    assert_eq!(scaled(&[], 5), Vec::<i32>::new());
}

#[test]
fn count_calls_counts_calls() {
    assert_eq!(count_calls(5), 5);
    assert_eq!(count_calls(1), 1);
}

#[test]
fn count_calls_handles_zero() {
    assert_eq!(count_calls(0), 0);
}

#[test]
fn sort_by_length_puts_short_words_first() {
    let mut words = words_from(&["бегемот", "кот", "пёс"]);
    sort_by_length(&mut words);
    assert_eq!(words, words_from(&["кот", "пёс", "бегемот"]));
}

#[test]
fn sort_by_length_keeps_empty_and_long() {
    let mut words = words_from(&["слон", "", "бык"]);
    sort_by_length(&mut words);
    assert_eq!(words, words_from(&["", "бык", "слон"]));
}

#[test]
fn sort_even_first_moves_even_to_front() {
    let mut numbers = [3, 9, 1, 2, 8];
    sort_even_first(&mut numbers);
    assert_eq!(numbers, [2, 8, 3, 9, 1]);
}

#[test]
fn sort_even_first_works_with_negative() {
    let mut numbers = [-4, 3, -1, 2];
    sort_even_first(&mut numbers);
    assert_eq!(numbers, [-4, 2, 3, -1]);
}

#[test]
fn make_prefixer_prepends_prefix() {
    let add = make_prefixer(String::from("Задача: "));
    assert_eq!(add("убрать"), "Задача: убрать");
    assert_eq!(add("проверить"), "Задача: проверить");
}

#[test]
fn make_prefixer_makes_independent_closures() {
    let shout = make_prefixer(String::from("Ура, "));
    let quiet = make_prefixer(String::from("тихо: "));
    assert_eq!(shout("выходной"), "Ура, выходной");
    assert_eq!(quiet("выходной"), "тихо: выходной");
}
