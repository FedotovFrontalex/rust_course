//! Тесты к задачам урока 8.2.

use super::report;
use super::stats;
use super::text;
use super::word_count;

#[test]
fn text_counts_words_and_spots_questions() {
    assert_eq!(text::word_count("кот пёс бык"), 3);
    assert_eq!(text::word_count("  "), 0);
    assert!(text::is_question("Который час?"));
    assert!(!text::is_question("Который час"));
}

#[test]
fn text_makes_initials() {
    assert_eq!(text::initials("Анна Борисовна Смирнова"), "А. Б. С.");
    assert_eq!(text::initials("кот"), "к.");
    assert_eq!(text::initials("  "), "");
}

#[test]
fn stats_sum_and_average() {
    assert_eq!(stats::total(&[1, 2, 3]), 6);
    assert_eq!(stats::total(&[]), 0);
    let average = stats::average(&[1, 2]).expect("числа есть");
    assert!((average - 1.5).abs() < 0.001);
    assert_eq!(stats::average(&[]), None);
}

#[test]
fn report_describes_values() {
    assert_eq!(
        report::line("цех", &[1, 2, 3]),
        "Отчёт «цех»: сумма 6, среднее 2"
    );
    assert_eq!(report::line("цех", &[]), "Отчёт «цех»: данных нет");
}

#[test]
fn stats_normalizes_to_unit_range() {
    let shares = stats::normalize(&[0, 5, 10], 0, 10);
    assert_eq!(shares.len(), 3);
    assert!((shares[0] - 0.0).abs() < 0.001);
    assert!((shares[1] - 0.5).abs() < 0.001);
    assert!((shares[2] - 1.0).abs() < 0.001);
    let flat = stats::normalize(&[3, 4], 5, 5);
    assert!(flat.iter().all(|share| share.abs() < 0.001));
}

#[test]
fn reexport_points_to_the_same_function() {
    assert_eq!(text::word_count("кот пёс"), word_count("кот пёс"));
}
