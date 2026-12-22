//! Тесты к практическим задачам экзамена по модулю 8.

use super::*;

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 0.001
}

fn names(texts: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for text in texts {
        result.push(String::from(*text));
    }
    result
}

#[test]
fn units_convert_values() {
    assert!(close(units::length::meters_to_feet(10.0), 32.8084));
    assert!(close(units::temperature::celsius_to_fahrenheit(100.0), 212.0));
    assert!(close(units::temperature::celsius_to_fahrenheit(-40.0), -40.0));
}

#[test]
fn reexport_opens_a_short_path() {
    assert!(close(meters_to_feet(1.0), 3.28084));
    assert_eq!(
        units::describe(10.0, 100.0),
        "10 м = 32.81 фт; 100 C = 212 F"
    );
}

#[test]
fn requirement_text_follows_the_caret_rule() {
    assert_eq!(requirement_text((1, 4, 2)), ">=1.4.2, <2.0.0");
    assert_eq!(requirement_text((0, 8, 0)), ">=0.8.0, <0.9.0");
    assert_eq!(requirement_text((0, 0, 3)), ">=0.0.3, <0.0.4");
}

fn sample() -> Workspace {
    Workspace {
        crates: names(&["cli", "core", "storage", "text"]),
        uses: vec![vec![1], vec![2, 3], vec![3], vec![]],
    }
}

#[test]
fn build_order_puts_dependencies_first() {
    assert_eq!(build_order(&sample()), ["text", "storage", "core", "cli"]);
}

#[test]
fn build_order_handles_independent_crates() {
    let space = Workspace {
        crates: names(&["a", "b"]),
        uses: vec![vec![], vec![]],
    };
    assert_eq!(build_order(&space), ["a", "b"]);
}
