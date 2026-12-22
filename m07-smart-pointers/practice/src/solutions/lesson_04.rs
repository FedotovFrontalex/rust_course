//! Эталонные решения задач урока 7.4.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

use std::cell::RefCell;
use std::rc::Rc;

/// Задача 1.
#[derive(Default)]
pub struct Counter {
    hits: RefCell<u32>,
}

impl Counter {
    /// Задача 1.
    pub fn new() -> Self {
        Counter {
            hits: RefCell::new(0),
        }
    }

    /// Задача 1.
    pub fn hit(&self) {
        *self.hits.borrow_mut() += 1;
    }

    /// Задача 1.
    pub fn hit_count(&self) -> u32 {
        *self.hits.borrow()
    }
}

/// Задача 2.
#[derive(Default)]
pub struct Names {
    inner: RefCell<Vec<String>>,
}

impl Names {
    /// Задача 2.
    pub fn new() -> Self {
        Names {
            inner: RefCell::new(Vec::new()),
        }
    }

    /// Задача 2.
    pub fn add(&self, name: &str) {
        self.inner.borrow_mut().push(String::from(name));
    }

    /// Задача 2.
    pub fn count(&self) -> usize {
        self.inner.borrow().len()
    }

    /// Задача 2.
    pub fn longest(&self) -> Option<String> {
        let names = self.inner.borrow();
        let mut best: Option<&String> = None;
        for name in names.iter() {
            let longer = match best {
                Some(current) => name.len() > current.len(),
                None => true,
            };
            if longer {
                best = Some(name);
            }
        }
        best.cloned()
    }
}

/// Задача 3.
pub fn safe_double(cell: &RefCell<i32>) -> bool {
    match cell.try_borrow_mut() {
        Ok(mut value) => {
            *value *= 2;
            true
        }
        Err(_) => false,
    }
}

/// Задача 4.
pub fn push_shared(list: &Rc<RefCell<Vec<i32>>>, value: i32) {
    list.borrow_mut().push(value);
}

/// Задача 4.
pub fn sum_shared(list: &Rc<RefCell<Vec<i32>>>) -> i32 {
    list.borrow().iter().sum()
}

/// Узел графа.
pub struct Node {
    pub name: String,
    pub neighbours: Vec<Rc<RefCell<Node>>>,
}

/// Задача 5.
pub fn connect(first: &Rc<RefCell<Node>>, second: &Rc<RefCell<Node>>) {
    first.borrow_mut().neighbours.push(Rc::clone(second));
    second.borrow_mut().neighbours.push(Rc::clone(first));
}

/// Задача 5.
pub fn degree(node: &Rc<RefCell<Node>>) -> usize {
    node.borrow().neighbours.len()
}

/// Задача 5.
pub fn neighbour_names(node: &Rc<RefCell<Node>>) -> Vec<String> {
    node.borrow()
        .neighbours
        .iter()
        .map(|other| other.borrow().name.clone())
        .collect()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
