//! Тесты к задачам урока 9.2.

use super::*;

#[test]
fn as_shorter_returns_the_same_text() {
    let text: &str = as_shorter("кот пёс");
    assert_eq!(text, "кот пёс");
    assert_eq!(as_shorter(""), "");
}

#[test]
fn static_items_join_a_shorter_list() {
    let owned = "лошадка";
    let mut list: Vec<&str> = Vec::new();
    add_static(&mut list, owned);
    add_static(&mut list, "кот");
    add_static(&mut list, "пёсик");
    assert_eq!(list.len(), 3);
    assert_eq!(shortest(&list), Some("кот"));
}

#[test]
fn shortest_of_empty_list_is_none() {
    let empty: Vec<&str> = Vec::new();
    assert_eq!(shortest(&empty), None);
}

#[test]
fn general_counter_suits_a_static_callback() {
    assert_eq!(count_chars("кот пёс"), 7);
    assert_eq!(measure(count_chars), 7);
}

#[test]
fn invariant_slot_demands_equal_lifetimes() {
    let mut slot: &str = "первый";
    replace(&mut slot, "второй");
    assert_eq!(slot, "второй");
    let mut text = String::from("черновик");
    replace_in(&mut text, "чистовик");
    assert_eq!(text, "чистовик");
}

#[test]
fn starred_shortens_a_whole_vector() {
    let words = shorten_all(vec!["кот", "пёс"]);
    assert_eq!(words, ["кот", "пёс"]);
    assert_eq!(shorten_all(Vec::new()), Vec::<&str>::new());
}
