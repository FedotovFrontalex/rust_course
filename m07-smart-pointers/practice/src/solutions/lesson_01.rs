//! Эталонные решения задач урока 7.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1.
pub fn wrap(value: i32) -> Box<i32> {
    Box::new(value)
}

/// Задача 1.
pub fn unwrap_box(boxed: Box<i32>) -> i32 {
    *boxed
}

/// Задача 2.
pub fn bump(boxed: &mut Box<i32>) {
    **boxed += 1;
}

/// Связный список из урока.
#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Задача 3.
pub fn list_len(list: &List) -> usize {
    match list {
        List::Cons(_, rest) => 1 + list_len(rest),
        List::Nil => 0,
    }
}

/// Задача 3.
pub fn push_front(list: List, value: i32) -> List {
    List::Cons(value, Box::new(list))
}

/// Фигура для задачи 4.
pub trait Shape {
    fn name(&self) -> String;
}

pub struct Circle;

pub struct Square;

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("круг")
    }
}

impl Shape for Square {
    fn name(&self) -> String {
        String::from("квадрат")
    }
}

/// Задача 4.
pub fn names_of(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    shapes.iter().map(|shape| shape.name()).collect()
}

/// Выражение для задачи 5.
#[derive(Debug)]
pub enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Задача 5.
pub fn evaluate(expr: &Expr) -> i32 {
    match expr {
        Expr::Num(value) => *value,
        Expr::Add(left, right) => evaluate(left) + evaluate(right),
        Expr::Mul(left, right) => evaluate(left) * evaluate(right),
    }
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
