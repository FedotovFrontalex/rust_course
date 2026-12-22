//! Тесты к задачам урока 20.1. «Принципы без наследования».

use super::*;

#[test]
fn user_id_rejects_zero() {
    assert_eq!(user_id(7), Ok(UserId(7)));
    assert_eq!(user_id(0), Err("идентификатор не может быть нулём"));
}

#[test]
fn area_computes_shapes() {
    assert_eq!(area(&Shape::Rect(2.0, 3.0)), 6.0);
    assert_eq!(area(&Shape::Circle(1.0)), std::f64::consts::PI);
}

#[test]
fn joined_puts_commas_between() {
    assert_eq!(joined(&[1, 2, 3]), "1, 2, 3");
    assert_eq!(joined(&[]), "");
    assert_eq!(joined(&[5]), "5");
}

#[test]
fn message_works_for_every_greeter() {
    assert_eq!(message(&RusGreeter), "say: привет");
    assert_eq!(message(&EnGreeter), "say: hello");
}

#[test]
fn notify_all_counts_non_empty() {
    let notifiers: Vec<Box<dyn Notifier>> = vec![Box::new(LoudNotifier), Box::new(QuietNotifier)];
    assert_eq!(notify_all(&notifiers, "тревога"), 1);
    assert_eq!(notify_all(&[], "тревога"), 0);
}
