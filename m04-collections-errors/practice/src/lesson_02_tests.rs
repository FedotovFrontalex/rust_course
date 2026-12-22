//! Тесты к задачам урока 4.2.

use super::*;
use std::collections::{HashMap, HashSet};

#[test]
fn from_pairs_builds_map() {
    let map = from_pairs(&[("Анна", 20), ("Борис", 22)]);
    assert_eq!(map.get("Анна"), Some(&20));
    assert_eq!(map.get("Борис"), Some(&22));
    assert_eq!(map.len(), 2);
}

#[test]
fn unique_words_ignores_repetitions() {
    let words = unique_words("кот пёс кот кот кит");
    assert_eq!(words.len(), 3);
    assert!(words.contains("кот"));
    assert!(words.contains("кит"));
    assert!(!words.contains("слон"));
}

#[test]
fn age_of_returns_copy_or_none() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Анна"), 20);
    assert_eq!(age_of(&ages, "Анна"), Some(20));
    assert_eq!(age_of(&ages, "Вера"), None);
}

#[test]
fn bump_increases_counter() {
    let mut counts = HashMap::new();
    bump(&mut counts, "кот");
    bump(&mut counts, "кот");
    bump(&mut counts, "пёс");
    assert_eq!(counts["кот"], 2);
    assert_eq!(counts["пёс"], 1);
}

#[test]
fn common_finds_shared_elements() {
    let mut first = HashSet::new();
    first.insert(1);
    first.insert(2);
    first.insert(3);
    let mut second = HashSet::new();
    second.insert(2);
    second.insert(3);
    second.insert(4);
    let shared = common(&first, &second);
    assert_eq!(shared.len(), 2);
    assert!(shared.contains(&2));
    assert!(shared.contains(&3));
    assert!(!shared.contains(&1));
}
