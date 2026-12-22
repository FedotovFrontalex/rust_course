//! Практические задачи экзамена по модулю 7.
//!
//! Проверка из папки `practice`: `cargo test exam`.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

/// Буфер для задачи 1: числа с меткой.
pub struct Buffer {
    pub data: Vec<i32>,
    pub label: String,
}

impl Buffer {
    /// Создаёт буфер с меткой.
    pub fn new(label: &str, data: Vec<i32>) -> Self {
        Buffer {
            data,
            label: String::from(label),
        }
    }
}

/// Задача 1. Разыменование: у буфера работают методы вектора.
impl Deref for Buffer {
    type Target = Vec<i32>;

    fn deref(&self) -> &Self::Target {
        // TODO: решите задачу
        todo!()
    }
}

/// Задача 1. При освобождении печатает: буфер «метка» освобождён.
impl Drop for Buffer {
    fn drop(&mut self) {
        // TODO: добавьте println!
    }
}

/// Дерево для задачи 2.
pub enum Tree {
    Leaf(i32),
    Branch(Box<Tree>, Box<Tree>),
}

/// Задача 2. Сумма чисел в листьях.
///
/// Пример: для листьев 1, 2 и 3 сумма равна 6.
#[allow(unused_variables)]
pub fn total(tree: &Tree) -> i32 {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Число уровней; у листа — один.
///
/// Пример: `Branch(Leaf(1), Leaf(2))` — два уровня.
#[allow(unused_variables)]
pub fn depth(tree: &Tree) -> usize {
    // TODO: решите задачу
    todo!()
}

/// Узел общего дерева для задачи 3.
pub struct Node {
    pub name: String,
    pub parent: RefCell<Weak<Node>>,
    pub children: RefCell<Vec<Rc<Node>>>,
}

/// Создаёт узел без родителя и детей.
pub fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Подключает потомка к родителю.
pub fn attach(parent: &Rc<Node>, child: &Rc<Node>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Задача 3. Название родителя; у корня — `None`.
#[allow(unused_variables)]
pub fn parent_name(unit: &Rc<Node>) -> Option<String> {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Имена детей в порядке добавления.
#[allow(unused_variables)]
pub fn child_names(unit: &Rc<Node>) -> Vec<String> {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Число шагов до корня; у корня — 0.
#[allow(unused_variables)]
pub fn node_depth(unit: &Rc<Node>) -> usize {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
