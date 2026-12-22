//! Эталонные решения задач урока 7.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::rc::Rc;

/// Общие настройки.
pub struct Settings {
    pub host: String,
    pub port: u16,
}

/// Задача 1.
pub fn make_settings() -> Rc<Settings> {
    Rc::new(Settings {
        host: String::from("example.com"),
        port: 8080,
    })
}

/// Задача 1.
pub fn same_settings(first: &Rc<Settings>, second: &Rc<Settings>) -> bool {
    Rc::ptr_eq(first, second)
}

/// Сервер с общими настройками.
pub struct Server {
    pub settings: Rc<Settings>,
}

/// Задача 2.
pub fn share(server: &Server) -> Rc<Settings> {
    Rc::clone(&server.settings)
}

/// Задача 3.
pub fn counts() -> (usize, usize) {
    let settings = make_settings();
    let inside;
    {
        let _second = Rc::clone(&settings);
        inside = Rc::strong_count(&settings);
    }
    let after = Rc::strong_count(&settings);
    (inside, after)
}

/// Задача 4.
pub fn describe(settings: &Rc<Settings>) -> String {
    format!(
        "{}:{}, владельцев: {}",
        settings.host,
        settings.port,
        Rc::strong_count(settings)
    )
}

/// Дерево с общими поддеревьями.
#[derive(Debug)]
pub enum Tree {
    Leaf(u32),
    Node(Vec<Rc<Tree>>),
}

/// Задача 5.
pub fn total(tree: &Tree) -> u32 {
    match tree {
        Tree::Leaf(value) => *value,
        Tree::Node(children) => {
            let mut sum = 0;
            for child in children {
                sum += total(child);
            }
            sum
        }
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
