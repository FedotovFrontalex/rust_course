//! Тесты к задачам урока 7.2.

use super::*;

fn rounded(value: &f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

#[test]
fn celsius_derefs_to_number() {
    let temperature = Celsius(36.6);
    assert!((*temperature - 36.6).abs() < 0.001);
}

#[test]
fn celsius_coerces_to_float_reference() {
    let temperature = Celsius(36.63);
    assert!((rounded(&temperature) - 36.6).abs() < 0.001);
}

#[test]
fn numbers_reads_and_changes_inner_vec() {
    let mut numbers = Numbers(vec![3, 1]);
    assert_eq!(numbers.len(), 2);
    assert_eq!(numbers[1], 1);
    assert!(!numbers.is_empty());
    numbers.push(2);
    numbers.sort();
    assert_eq!(numbers.iter().sum::<i32>(), 6);
}

#[test]
fn numbers_coerces_to_slice() {
    let numbers = Numbers(vec![3, 1, 2]);
    assert_eq!(total(&numbers), 6);
}

#[test]
fn connection_logs_when_dropped() {
    let mut log = Vec::new();
    {
        let _connection = Connection {
            host: String::from("example.com"),
            log: &mut log,
        };
    }
    assert_eq!(log, vec![String::from("закрыто: example.com")]);
}

#[test]
fn connection_logs_each_drop() {
    let mut log = Vec::new();
    let first = Connection {
        host: String::from("a"),
        log: &mut log,
    };
    std::mem::drop(first);
    let second = Connection {
        host: String::from("b"),
        log: &mut log,
    };
    drop(second);
    assert_eq!(log.len(), 2);
    assert_eq!(log[1], "закрыто: b");
}

#[test]
fn session_derefs_to_user_and_logs_exit() {
    let mut log = Vec::new();
    {
        let session = Session {
            user: String::from("Анна"),
            log: &mut log,
        };
        assert_eq!(session.len(), 8);
        let name: &str = &session;
        assert_eq!(name, "Анна");
    }
    assert_eq!(log, vec![String::from("выход: Анна")]);
}

#[test]
fn fixed_stack_reads_as_slice() {
    let stack = FixedStack {
        items: vec![10, 20, 30],
    };
    assert_eq!(stack.len(), 3);
    assert_eq!(stack[2], 30);
    assert_eq!(total(&stack), 60);
}

#[test]
fn fixed_stack_changes_elements_through_slice() {
    let mut stack = FixedStack {
        items: vec![10, 20, 30],
    };
    stack[0] = 40;
    stack.sort();
    assert_eq!(stack.items, vec![20, 30, 40]);
}
