//! Эталонные решения практических задач экзамена по модулю 7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

/// Буфер для задачи 1.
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

/// Задача 1.
impl Deref for Buffer {
    type Target = Vec<i32>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

/// Задача 1.
impl Drop for Buffer {
    fn drop(&mut self) {
        println!("буфер «{}» освобождён", self.label);
    }
}

/// Дерево для задачи 2.
pub enum Tree {
    Leaf(i32),
    Branch(Box<Tree>, Box<Tree>),
}

/// Задача 2.
pub fn total(tree: &Tree) -> i32 {
    match tree {
        Tree::Leaf(value) => *value,
        Tree::Branch(left, right) => total(left) + total(right),
    }
}

/// Задача 2.
pub fn depth(tree: &Tree) -> usize {
    match tree {
        Tree::Leaf(_) => 1,
        Tree::Branch(left, right) => {
            let left_depth = depth(left);
            let right_depth = depth(right);
            if left_depth > right_depth {
                1 + left_depth
            } else {
                1 + right_depth
            }
        }
    }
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

/// Задача 3.
pub fn parent_name(unit: &Rc<Node>) -> Option<String> {
    unit.parent.borrow().upgrade().map(|parent| parent.name.clone())
}

/// Задача 3.
pub fn child_names(unit: &Rc<Node>) -> Vec<String> {
    let mut names = Vec::new();
    for child in unit.children.borrow().iter() {
        names.push(child.name.clone());
    }
    names
}

/// Задача 3.
pub fn node_depth(unit: &Rc<Node>) -> usize {
    let mut steps = 0;
    let mut current = unit.parent.borrow().upgrade();
    while let Some(parent) = current {
        steps += 1;
        current = parent.parent.borrow().upgrade();
    }
    steps
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
