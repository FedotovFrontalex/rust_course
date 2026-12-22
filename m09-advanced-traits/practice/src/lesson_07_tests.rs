//! Тесты к задачам урока 9.7.

use super::*;

#[test]
fn parse_skips_unparseable_lines() {
    assert_eq!(parse_all(&["12", "кот", "7", "-3"]), [12, 7, -3]);
    assert_eq!(parse_all(&["кот", "пёс"]), Vec::<i32>::new());
}

#[test]
fn lookup_borrows_without_building_a_key() {
    let mut ages = HashMap::new();
    ages.insert(String::from("анна"), 30);
    assert_eq!(lookup(&ages, "анна"), Some(&30));
    assert_eq!(lookup(&ages, "борис"), None);
}

#[test]
fn set_drops_duplicates() {
    let words = vec![
        String::from("кот"),
        String::from("пёс"),
        String::from("кот"),
    ];
    let set = to_set(words);
    assert_eq!(set.len(), 2);
    assert!(set.contains("кот"));
    assert!(set.contains("пёс"));
}

#[test]
fn swap_returns_the_old_value() {
    let mut title = String::from("старый");
    let old = swap_out(&mut title, String::from("новый"));
    assert_eq!(old, "старый");
    assert_eq!(title, "новый");
}

#[test]
fn starred_sums_each_window() {
    assert_eq!(windows_total(&[1, 2, 3, 4], 2), [3, 5, 7]);
    assert_eq!(windows_total(&[1, 2], 5), Vec::<u32>::new());
}
