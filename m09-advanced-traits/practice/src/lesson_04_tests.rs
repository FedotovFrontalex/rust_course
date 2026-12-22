//! Тесты к задачам урока 9.4.

use super::*;

#[test]
fn describe_works_for_unsized_types() {
    assert_eq!(describe("кот"), "\"кот\"");
    assert_eq!(describe(&[1, 2][..]), "[1, 2]");
    assert_eq!(describe(&42), "42");
}

#[test]
fn ids_keep_their_kind_and_stay_small() {
    assert_eq!(Id::<User>::new(7).value(), 7);
    assert_eq!(Id::<Order>::new(9).value(), 9);
    assert_eq!(std::mem::size_of::<Id<Order>>(), 8);
    assert_eq!(std::mem::size_of::<Id<User>>(), std::mem::size_of::<u64>());
}

#[test]
fn kind_is_found_by_downcast() {
    assert_eq!(kind_of(&7_i32), "число");
    assert_eq!(kind_of(&String::from("кот")), "строка");
    assert_eq!(kind_of(&1.5_f64), "другое");
    assert_eq!(kind_of(&"кот"), "другое");
}

#[test]
fn code_ignores_case_and_prints_uppercase() {
    assert_eq!(Code::new("abc-1"), Code::new("ABC-1"));
    assert_ne!(Code::new("abc-1"), Code::new("abc-2"));
    assert_eq!(Code::new("abc-1").to_string(), "ABC-1");
}

#[test]
fn starred_extracts_a_number_from_a_box() {
    assert_eq!(as_number(Box::new(5)).unwrap(), 5);
    assert!(as_number(Box::new("кот")).is_err());
}
