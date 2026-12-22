//! Тесты к задачам урока 5.7.

use super::*;

#[test]
fn vector_adds() {
    let first = Vector { x: 1, y: 2 };
    let second = Vector { x: 10, y: 20 };
    assert_eq!(first + second, Vector { x: 11, y: 22 });
}

#[test]
fn position_adds_delta() {
    let start = Position { x: 5, y: 5 };
    let step = Delta { dx: 3, dy: -2 };
    assert_eq!(start + step, Position { x: 8, y: 3 });
}

#[test]
fn vector_scales() {
    let vector = Vector { x: 3, y: -2 };
    assert_eq!(vector * 2, Vector { x: 6, y: -4 });
}

#[test]
fn schedule_reads_hours_by_day() {
    let schedule = Schedule::sample();
    assert_eq!(schedule["вт"], 4);
    assert_eq!(schedule["ср"], 6);
}

#[test]
#[should_panic(expected = "нет такого дня")]
fn schedule_reports_unknown_day() {
    let schedule = Schedule::sample();
    let _ = schedule["чт"];
}

#[test]
fn schedule_changes_hours_by_day() {
    let mut schedule = Schedule::sample();
    schedule["вт"] = 5;
    assert_eq!(schedule["вт"], 5);
}

#[test]
fn reversed_prints_in_reverse_order() {
    let numbers = Reversed(vec![1, 2, 3]);
    assert_eq!(numbers.to_string(), "3 2 1");
}
