//! Тесты к задачам урока 7.4.

use super::*;

fn node(name: &str) -> Node {
    Node {
        name: String::from(name),
        neighbours: Vec::new(),
    }
}

#[test]
fn counter_counts_hits() {
    let counter = Counter::new();
    assert_eq!(counter.hit_count(), 0);
    counter.hit();
    counter.hit();
    counter.hit();
    assert_eq!(counter.hit_count(), 3);
}

#[test]
fn names_adds_and_reads() {
    let names = Names::new();
    assert_eq!(names.count(), 0);
    names.add("кот");
    names.add("бегемот");
    assert_eq!(names.count(), 2);
    assert_eq!(names.longest(), Some(String::from("бегемот")));
}

#[test]
fn names_longest_of_empty_is_none() {
    assert_eq!(Names::new().longest(), None);
}

#[test]
fn safe_double_doubles_unborrowed_value() {
    let cell = RefCell::new(21);
    assert!(safe_double(&cell));
    assert_eq!(*cell.borrow(), 42);
}

#[test]
fn safe_double_refuses_when_borrowed() {
    let cell = RefCell::new(21);
    let reader = cell.borrow();
    assert!(!safe_double(&cell));
    drop(reader);
    assert_eq!(*cell.borrow(), 21);
}

#[test]
fn shared_list_is_seen_by_all_owners() {
    let list = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&list);
    push_shared(&list, 3);
    assert_eq!(sum_shared(&other), 6);
}

#[test]
fn graph_connects_nodes_both_ways() {
    let first = Rc::new(RefCell::new(node("первый")));
    let second = Rc::new(RefCell::new(node("второй")));
    connect(&first, &second);
    assert_eq!(degree(&first), 1);
    assert_eq!(degree(&second), 1);
    assert_eq!(neighbour_names(&first), vec![String::from("второй")]);
    assert_eq!(neighbour_names(&second), vec![String::from("первый")]);
}
