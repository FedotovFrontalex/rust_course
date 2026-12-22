//! Тесты к практическим задачам экзамена по модулю 4.

use super::*;

#[test]
fn unique_in_order_keeps_first_appearance() {
    assert_eq!(unique_in_order(&[3, 1, 3, 2, 1]), [3, 1, 2]);
    assert_eq!(unique_in_order(&[7, 7, 7]), [7]);
    assert_eq!(unique_in_order(&[]), Vec::<i32>::new());
}

#[test]
fn phone_book_adds_and_looks_up() {
    let mut book = PhoneBook::new();
    assert!(book.add(String::from("Анна"), String::from("11-11")));
    assert!(!book.add(String::from("Анна"), String::from("22-22")));
    assert_eq!(book.lookup("Анна"), Some("11-11"));
    assert_eq!(book.lookup("Вера"), None);
}

#[test]
fn phone_book_removes_entries() {
    let mut book = PhoneBook::new();
    assert!(!book.remove("Борис"));
    assert!(book.add(String::from("Борис"), String::from("33-33")));
    assert!(book.remove("Борис"));
    assert_eq!(book.lookup("Борис"), None);
}

#[test]
fn sum_lines_adds_numbers_and_skips_empty_lines() {
    assert_eq!(sum_lines("10\n\n20\n"), Ok(30));
    assert_eq!(sum_lines(""), Ok(0));
}

#[test]
fn sum_lines_reports_bad_line() {
    assert_eq!(
        sum_lines("10\nкот\n20\n"),
        Err(String::from("строка 2 — не число"))
    );
}
