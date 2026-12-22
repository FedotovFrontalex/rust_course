//! Тесты к задачам урока 10.3: зависимости подменяются моками `mockall`
//! и настоящими файлами во временной папке.

use super::*;
use mockall::predicate::eq;
use std::fs;
use tempfile::TempDir;

#[test]
fn delivered_counts_only_successes() {
    let mut notifier = MockNotifier::new();
    notifier
        .expect_send()
        .withf(|address: &str, text: &str| {
            address == "a@example.com" && text == "встреча"
        })
        .returning(|_, _| Ok(()));
    notifier
        .expect_send()
        .withf(|address: &str, text: &str| {
            address == "b@example.com" && text == "встреча"
        })
        .returning(|_, _| Err(String::from("ящик переполнен")));
    notifier
        .expect_send()
        .withf(|address: &str, text: &str| {
            address == "c@example.com" && text == "встреча"
        })
        .returning(|_, _| Ok(()));

    assert_eq!(
        delivered(
            &notifier,
            &["a@example.com", "b@example.com", "c@example.com"],
            "встреча",
        ),
        2
    );
}

#[test]
fn stops_at_the_first_failure() {
    let mut notifier = MockNotifier::new();
    notifier
        .expect_send()
        .withf(|address: &str, _| address == "a@example.com")
        .returning(|_, _| Ok(()));
    notifier
        .expect_send()
        .withf(|address: &str, _| address == "b@example.com")
        .returning(|_, _| Err(String::from("ящик переполнен")));
    notifier
        .expect_send()
        .withf(|address: &str, _| address == "c@example.com")
        .never()
        .returning(|_, _| Ok(()));

    let result = notify_until_failure(
        &notifier,
        &["a@example.com", "b@example.com", "c@example.com"],
        "встреча",
    );

    assert_eq!(result, Err(String::from("ящик переполнен")));
}

#[test]
fn working_days_keep_the_usual_ones() {
    let mut calendar = MockCalendar::new();
    calendar
        .expect_is_holiday()
        .with(eq(1))
        .return_const(true);
    calendar
        .expect_is_holiday()
        .with(eq(2))
        .return_const(false);
    calendar
        .expect_is_holiday()
        .with(eq(3))
        .return_const(true);

    assert_eq!(working_days(&calendar, &[1, 2, 3]), [2]);
    assert!(working_days(&calendar, &[]).is_empty());
}

#[test]
fn first_working_day_skips_holidays() {
    let mut calendar = MockCalendar::new();
    calendar
        .expect_is_holiday()
        .with(eq(5))
        .return_const(true);
    calendar
        .expect_is_holiday()
        .with(eq(6))
        .return_const(true);
    calendar
        .expect_is_holiday()
        .with(eq(7))
        .return_const(false);

    assert_eq!(first_working_day(&calendar, 5), 7);
    assert_eq!(first_working_day(&calendar, 7), 7);
}

#[test]
fn starred_merges_files_from_a_temporary_folder() {
    let dir = TempDir::new().expect("временная папка создана");
    fs::write(dir.path().join("a.txt"), "первый ").expect("файл записан");
    fs::write(dir.path().join("b.txt"), "второй").expect("файл записан");

    let merged = merge_files(dir.path(), &["a.txt", "b.txt"], "весь.txt").expect("склейка прошла");

    assert_eq!(merged, 2);
    assert_eq!(
        fs::read_to_string(dir.path().join("весь.txt")).expect("файл читается"),
        "первый второй"
    );
    assert!(merge_files(dir.path(), &["a.txt", "нет.txt"], "ещё.txt").is_err());
}
