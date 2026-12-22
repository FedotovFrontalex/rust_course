//! Тесты к задачам урока 3.1.

use super::*;

fn member(name: &str, age: u8) -> Member {
    Member {
        name: String::from(name),
        age,
    }
}

#[test]
fn make_member_creates_structure() {
    let created = make_member(String::from("Анна"), 20);
    assert_eq!(created.name, "Анна");
    assert_eq!(created.age, 20);
}

#[test]
fn is_adult_checks_age_against_eighteen() {
    assert!(is_adult(&member("Анна", 20)));
    assert!(is_adult(&member("Пётр", 18)));
    assert!(!is_adult(&member("Игорь", 17)));
}

#[test]
fn celebrate_birthday_increases_age() {
    let mut person = member("Анна", 19);
    celebrate_birthday(&mut person);
    assert_eq!(person.age, 20);
    assert_eq!(person.name, "Анна");
}

#[test]
fn with_age_keeps_name_and_original() {
    let original = member("Анна", 20);
    let changed = with_age(&original, 21);
    assert_eq!(changed.name, "Анна");
    assert_eq!(changed.age, 21);
    assert_eq!(original.age, 20);
}

#[test]
fn older_returns_elder_member() {
    let anna = member("Анна", 20);
    let boris = member("Борис", 22);
    assert_eq!(older(&anna, &boris).name, "Борис");
    assert_eq!(older(&boris, &anna).name, "Борис");
    assert_eq!(older(&anna, &member("Вера", 20)).name, "Анна");
}
