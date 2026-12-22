//! Тесты к задачам урока 20.4. «Статическая или динамическая диспетчеризация».

use super::*;

#[test]
fn choose_dispatch_by_criteria() {
    assert_eq!(choose_dispatch(true, false), "статическая: дженерик");
    assert_eq!(choose_dispatch(false, true), "динамическая: Box<dyn>");
    assert_eq!(choose_dispatch(false, false), "статическая: дженерик");
}

#[test]
fn dyn_problem_names_reasons() {
    assert_eq!(
        dyn_problem("self_by_value"),
        "метод с Self по значению несовместим без Self: Sized"
    );
    assert_eq!(dyn_problem("magic"), "неизвестный признак");
}

#[test]
fn largest_is_generic_over_types() {
    assert_eq!(largest(&[3, 7, 1]), Some(7));
    assert_eq!(largest(&[2.5, 1.0]), Some(2.5));
    assert_eq!(largest::<i32>(&[]), None);
}

#[test]
fn total_area_sums_mixed_shapes() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let expected = std::f64::consts::PI + 4.0;
    assert!((total_area(&shapes) - expected).abs() < 1e-9);
    assert_eq!(total_area(&[]), 0.0);
}

#[test]
fn both_dispatch_forms_agree() {
    let cubes = [Cube(2.0), Cube(3.0)];
    let boxed: Vec<Box<dyn Volume>> = vec![Box::new(Cube(2.0)), Box::new(Cube(3.0))];
    assert_eq!(total_static(&cubes), 35.0);
    assert_eq!(total_dyn(&boxed), total_static(&cubes));
}
