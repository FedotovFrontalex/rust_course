//! Задачи урока 7.1. `Box<T>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Упаковка: значение в куче.
///
/// Пример: `*wrap(5)` даёт 5.
#[allow(unused_variables)]
pub fn wrap(value: i32) -> Box<i32> {
    // TODO: Box::new(value)
    todo!()
}

/// Задача 1. Распаковка: значение из `Box`.
#[allow(unused_variables)]
pub fn unwrap_box(boxed: Box<i32>) -> i32 {
    // TODO: *boxed
    todo!()
}

/// Задача 2. Увеличить число в `Box` на единицу.
#[allow(unused_variables)]
pub fn bump(boxed: &mut Box<i32>) {
    // TODO: **boxed += 1;
    todo!()
}

/// Связный список из урока.
#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Задача 3. Количество элементов списка.
///
/// Пример: список 1 → 2 → 3 имеет длину 3.
#[allow(unused_variables)]
pub fn list_len(list: &List) -> usize {
    // TODO: рекурсивный match
    todo!()
}

/// Задача 3. Новый список, в котором число стоит перед элементами старого.
///
/// Пример: для списка из одного элемента и числа 1 получается список длины 2.
#[allow(unused_variables)]
pub fn push_front(list: List, value: i32) -> List {
    // TODO: List::Cons(value, Box::new(list))
    todo!()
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

/// Задача 4. Имена фигур — в том порядке, в каком они идут.
///
/// Пример: для квадрата и круга — `["квадрат", "круг"]`.
#[allow(unused_variables)]
pub fn names_of(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    // TODO: for shape in shapes { … shape.name() … }
    todo!()
}

/// Выражение для задачи 5.
#[derive(Debug)]
pub enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Задача 5 со звёздочкой. Значение выражения.
///
/// Пример: «(2 + 3) × 4» равно 20.
#[allow(unused_variables)]
pub fn evaluate(expr: &Expr) -> i32 {
    // TODO: рекурсивный match по трём вариантам
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
