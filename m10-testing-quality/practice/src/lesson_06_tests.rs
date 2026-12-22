//! Тесты к задачам урока 10.6. Они используют ту форму интерфейса,
//! которую советует Clippy, поэтому собираются только после исправлений.

use super::*;

#[test]
fn total_accepts_any_slice() {
    let values = [1, 2, 3];
    assert_eq!(total(&values), 6);
    assert_eq!(total(&[]), 0);
    assert_eq!(total(&vec![4, 5]), 9);
}

#[test]
fn stack_has_default_and_is_empty() {
    let mut stack = Stack::default();
    assert!(stack.is_empty());

    stack.push(7);

    assert!(!stack.is_empty());
    assert_eq!(stack.len(), 1);
    assert_eq!(stack.pop(), Some(7));
    assert!(stack.is_empty());
    assert_eq!(Stack::new().len(), 0);
}

#[test]
fn money_is_added_with_plus() {
    let bread = Money { rubles: 40 };
    let milk = Money { rubles: 90 };
    let paid = bread + milk;

    assert_eq!(paid, Money { rubles: 130 });
}

#[test]
fn password_turns_into_string() {
    let password = Password::new("секрет");
    assert!(password.matches("секрет"));

    let text = String::from(password);

    assert_eq!(text, "секрет");
}

#[test]
fn starred_counter_methods_borrow() {
    let counter = Counter { value: 5 };
    assert!(!counter.is_zero());
    assert_eq!(counter.to_text(), "5");
    assert!(Counter { value: 0 }.is_zero());
}
