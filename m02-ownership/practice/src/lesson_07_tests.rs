//! Тесты к задачам урока 2.7.

use super::*;

#[test]
fn move_then_use_fix_returns_string_and_length() {
    let result = move_then_use_fix(String::from("кот"));
    assert_eq!(result.0, "кот");
    assert_eq!(result.1, 6);
}

#[test]
fn append_twice_uses_one_mutable_reference() {
    let mut text = String::from("Стоп");
    append_twice(&mut text);
    assert_eq!(text, "Стоп!?");
}

#[test]
fn last_word_returns_last_word() {
    assert_eq!(last_word("кот пёс кит"), "кит");
    assert_eq!(last_word("одно"), "одно");
    assert_eq!(last_word(""), "");
}

#[test]
fn return_owned_not_reference_gives_owned_string() {
    assert_eq!(return_owned_not_reference(7), "Код: 7");
    assert_eq!(return_owned_not_reference(-1), "Код: -1");
}
