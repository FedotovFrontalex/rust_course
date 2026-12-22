//! Тесты к задачам урока 2.8.

use super::*;

#[test]
fn own_and_trim_trims_and_returns_owned_string() {
    assert_eq!(own_and_trim(String::from("  кот  ")), "кот");
    assert_eq!(own_and_trim(String::from("без пробелов")), "без пробелов");
}

#[test]
fn swap_values_exchanges_strings() {
    let mut first = String::from("кот");
    let mut second = String::from("пёс");
    swap_values(&mut first, &mut second);
    assert_eq!(first, "пёс");
    assert_eq!(second, "кот");
}

#[test]
fn take_and_replace_leaves_placeholder() {
    let mut text = String::from("черновик");
    let taken = take_and_replace(&mut text);
    assert_eq!(taken, "черновик");
    assert_eq!(text, "пусто");
}

#[test]
fn append_with_length_appends_and_returns_length() {
    let mut text = String::from("кот");
    let length = append_with_length(&mut text, "-пёс");
    assert_eq!(text, "кот-пёс");
    assert_eq!(length, 13);
}

#[test]
fn merge_joins_words_with_spaces() {
    assert_eq!(merge(&["кот", "пёс", "кит"]), "кот пёс кит");
    assert_eq!(merge(&["одно"]), "одно");
    assert_eq!(merge(&[]), "");
}
