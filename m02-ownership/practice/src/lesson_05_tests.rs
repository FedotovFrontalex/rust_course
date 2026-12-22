//! Тесты к задачам урока 2.5.

use super::*;

#[test]
fn longest_returns_string_with_more_characters() {
    assert_eq!(longest("кот", "бегемот"), "бегемот");
    assert_eq!(longest("программа", "код"), "программа");
    assert_eq!(longest("дом", "кот"), "дом");
}

#[test]
fn longest_works_with_owned_strings() {
    let first = String::from("бегемот");
    let second = String::from("кот");
    assert_eq!(longest(&first, &second), "бегемот");
}

#[test]
fn shortest_returns_smaller_slice() {
    let long = [1, 2, 3];
    let short = [9];
    assert_eq!(shortest(&long, &short).len(), 1);
    assert_eq!(shortest(&long, &short)[0], 9);
    assert_eq!(shortest(&short, &long).len(), 1);
    assert_eq!(shortest(&short, &short).len(), 1);
}

#[test]
fn prefix_cuts_first_bytes() {
    assert_eq!(prefix("Привет", 6), "При");
    assert_eq!(prefix("program", 4), "prog");
    assert_eq!(prefix("кот", 0), "");
}

#[test]
fn status_name_covers_all_codes() {
    assert_eq!(status_name(0), "Успех");
    assert_eq!(status_name(1), "Предупреждение");
    assert_eq!(status_name(99), "Ошибка");
    let message: &'static str = status_name(0);
    assert_eq!(message, "Успех");
}

#[test]
fn longest_of_three_finds_longest() {
    assert_eq!(longest_of_three("кот", "бегемот", "пёс"), "бегемот");
    assert_eq!(longest_of_three("аа", "бб", "в"), "аа");
    assert_eq!(longest_of_three("а", "б", "вв"), "вв");
}
