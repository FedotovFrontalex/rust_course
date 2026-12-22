//! Тесты к экзамену по модулю 10: примеры, свойство, мок и временная папка.

use super::*;
use mockall::predicate::eq;
use mockall::Sequence;
use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn task_1_examples() {
    assert!(is_balanced(""));
    assert!(is_balanced("(()())"));
    assert!(!is_balanced("())"));
    assert!(!is_balanced(")("));
    assert!(!is_balanced("(()"));
    assert!(!is_balanced("(a)"));
}

proptest! {
    #[test]
    fn task_1_matches_the_naive_version(text in "[()]{0,30}") {
        prop_assert_eq!(is_balanced(&text), is_balanced_naive(&text));
    }
}

#[test]
fn task_2_transfer_calls_withdraw_then_deposit() {
    let mut sequence = Sequence::new();
    let mut ledger = MockLedger::new();
    ledger
        .expect_withdraw()
        .with(eq(1), eq(50))
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_, _| Ok(()));
    ledger
        .expect_deposit()
        .with(eq(2), eq(50))
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_, _| ());

    assert_eq!(transfer(&mut ledger, 1, 2, 50), Ok(()));
}

#[test]
fn task_2_failed_withdraw_stops_the_transfer() {
    let mut ledger = MockLedger::new();
    ledger
        .expect_withdraw()
        .with(eq(1), eq(500))
        .times(1)
        .returning(|_, _| Err(String::from("недостаточно средств")));
    ledger
        .expect_deposit()
        .never()
        .returning(|_, _| ());

    let result = transfer(&mut ledger, 1, 2, 500);

    assert_eq!(result, Err(String::from("недостаточно средств")));
}

#[test]
fn task_3_report_round_trips_in_a_temporary_folder() {
    let dir = TempDir::new().expect("временная папка создана");
    let path = save_report(dir.path(), "report.txt", &[3, 15, 800]).expect("файл записан");

    assert_eq!(path, dir.path().join("report.txt"));
    assert_eq!(
        fs::read_to_string(&path).expect("файл читается"),
        "3\n15\n800\n"
    );
    assert_eq!(read_report(&path).expect("файл читается"), [3, 15, 800]);
    assert!(read_report(&dir.path().join("нет.txt")).is_err());
}
