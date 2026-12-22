//! Задачи урока 7.3. `Rc<T>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

use std::rc::Rc;

/// Общие настройки.
pub struct Settings {
    pub host: String,
    pub port: u16,
}

/// Задача 1. Настройки в `Rc`: адрес `example.com`, порт 8080.
pub fn make_settings() -> Rc<Settings> {
    // TODO: Rc::new(Settings { … })
    todo!()
}

/// Задача 1. Указывают ли два `Rc` на одни и те же настройки.
#[allow(unused_variables)]
pub fn same_settings(first: &Rc<Settings>, second: &Rc<Settings>) -> bool {
    // TODO: Rc::ptr_eq(first, second)
    todo!()
}

/// Сервер с общими настройками.
pub struct Server {
    pub settings: Rc<Settings>,
}

/// Задача 2. Настройки сервера как отдельный владелец.
#[allow(unused_variables)]
pub fn share(server: &Server) -> Rc<Settings> {
    // TODO: Rc::clone(&server.settings)
    todo!()
}

/// Задача 3. Счётчик владельцев внутри блока со вторым владельцем и после него.
pub fn counts() -> (usize, usize) {
    // TODO: создать настройки, во вложенном блоке добавить владельца, сделать два замера
    todo!()
}

/// Задача 4. Описание вида «example.com:8080, владельцев: 2».
#[allow(unused_variables)]
pub fn describe(settings: &Rc<Settings>) -> String {
    // TODO: format!("{}:{}, владельцев: {}", …)
    todo!()
}

/// Дерево с общими поддеревьями.
#[derive(Debug)]
pub enum Tree {
    Leaf(u32),
    Node(Vec<Rc<Tree>>),
}

/// Задача 5 со звёздочкой. Сумма чисел во всём дереве.
///
/// Пример: поддерево с суммой 20, вставленное дважды, даёт 40.
#[allow(unused_variables)]
pub fn total(tree: &Tree) -> u32 {
    // TODO: рекурсивный match
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
