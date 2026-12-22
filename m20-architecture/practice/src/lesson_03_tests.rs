//! Тесты к задачам урока 20.3. «Идиомы языка».

use super::*;

#[test]
fn valid_transition_gates_stages() {
    assert!(valid_transition(Stage::Draft, Stage::Paid));
    assert!(valid_transition(Stage::Paid, Stage::Shipped));
    assert!(!valid_transition(Stage::Draft, Stage::Shipped));
    assert!(!valid_transition(Stage::Shipped, Stage::Paid));
}

#[test]
fn scope_work_writes_begin_end() {
    let mut log = Vec::new();
    scope_work(&mut log);
    assert_eq!(
        log,
        vec![
            String::from("начало"),
            String::from("работа"),
            String::from("конец"),
        ]
    );
}

#[test]
fn shout_yells_the_text() {
    assert_eq!("привет".shout(), "ПРИВЕТ!");
    assert_eq!("a b".shout(), "A B!");
}

#[test]
fn area_dispatches_by_variant() {
    assert_eq!(Shape::Circle(1.0).area(), std::f64::consts::PI);
    assert_eq!(Shape::Square(2.0).area(), 4.0);
}

#[test]
fn second_max_picks_next_unique() {
    assert_eq!([1, 5, 3].second_max(), Some(3));
    assert_eq!([5, 5].second_max(), None);
    assert_eq!([3].second_max(), None);
    assert_eq!([].second_max(), None);
}
