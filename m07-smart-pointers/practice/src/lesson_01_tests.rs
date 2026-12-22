//! Тесты к задачам урока 7.1.

use super::*;

fn sample_list() -> List {
    List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    )
}

fn sample_expr() -> Expr {
    let two = Box::new(Expr::Num(2));
    let three = Box::new(Expr::Num(3));
    Expr::Mul(Box::new(Expr::Add(two, three)), Box::new(Expr::Num(4)))
}

#[test]
fn wrap_and_unbox_move_value_to_heap_and_back() {
    let boxed = wrap(5);
    assert_eq!(*boxed, 5);
    assert_eq!(unwrap_box(boxed), 5);
}

#[test]
fn bump_changes_value_inside_box() {
    let mut value = Box::new(5);
    bump(&mut value);
    bump(&mut value);
    assert_eq!(*value, 7);
}

#[test]
fn list_len_counts_elements() {
    assert_eq!(list_len(&sample_list()), 3);
    assert_eq!(list_len(&List::Nil), 0);
}

#[test]
fn push_front_adds_element() {
    let list = push_front(List::Nil, 2);
    let list = push_front(list, 1);
    assert_eq!(list_len(&list), 2);
    assert!(matches!(list, List::Cons(1, _)));
}

#[test]
fn names_of_lists_shapes_in_order() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square), Box::new(Circle)];
    let names: Vec<String> = names_of(&shapes);
    assert_eq!(names, vec![String::from("квадрат"), String::from("круг")]);
    assert_eq!(names_of(&[]).len(), 0);
}

#[test]
fn evaluate_computes_expression() {
    assert_eq!(evaluate(&Expr::Num(7)), 7);
    assert_eq!(evaluate(&sample_expr()), 20);
}

#[test]
fn evaluate_handles_nested_operations() {
    let left = Box::new(Expr::Mul(Box::new(Expr::Num(3)), Box::new(Expr::Num(4))));
    let right = Box::new(Expr::Mul(Box::new(Expr::Num(5)), Box::new(Expr::Num(6))));
    assert_eq!(evaluate(&Expr::Add(left, right)), 42);
}
