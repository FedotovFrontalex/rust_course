//! Эталонные решения задач урока 7.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Настройки, за которыми наблюдают.
pub struct Settings {
    pub host: String,
}

/// Задача 1.
pub fn make_observer(settings: &Rc<Settings>) -> Weak<Settings> {
    Rc::downgrade(settings)
}

/// Задача 1.
pub fn is_alive(observer: &Weak<Settings>) -> bool {
    observer.upgrade().is_some()
}

/// Задача 2.
pub fn alive_text(observer: &Weak<String>) -> String {
    match observer.upgrade() {
        Some(value) => value.to_string(),
        None => String::from("значение уничтожено"),
    }
}

/// Узел дерева для задачи 3.
pub struct TreeNode {
    pub name: String,
    pub parent: RefCell<Weak<TreeNode>>,
}

/// Задача 3.
pub fn set_parent(child: &Rc<TreeNode>, parent: &Rc<TreeNode>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
}

/// Задача 3.
pub fn parent_name(child: &Rc<TreeNode>) -> Option<String> {
    child
        .parent
        .borrow()
        .upgrade()
        .map(|parent| parent.name.clone())
}

/// Журнал для задачи 4.
pub struct Logger {
    pub name: String,
}

/// Задача 4.
pub fn alive_names(observers: &[Weak<Logger>]) -> Vec<String> {
    observers
        .iter()
        .filter_map(|weak| weak.upgrade())
        .map(|logger| logger.name.clone())
        .collect()
}

/// Элемент дерева для задачи 5.
pub struct Item {
    pub name: String,
    pub parent: RefCell<Weak<Item>>,
    pub children: RefCell<Vec<Rc<Item>>>,
}

/// Задача 5.
pub fn attach(parent: &Rc<Item>, child: &Rc<Item>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Задача 5.
pub fn child_names(node: &Rc<Item>) -> Vec<String> {
    node.children
        .borrow()
        .iter()
        .map(|child| child.name.clone())
        .collect()
}

/// Задача 5.
pub fn item_parent_name(node: &Rc<Item>) -> Option<String> {
    node.parent
        .borrow()
        .upgrade()
        .map(|parent| parent.name.clone())
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
