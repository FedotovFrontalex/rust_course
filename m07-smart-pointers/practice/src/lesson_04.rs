//! Задачи урока 7.4. `RefCell<T>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.

use std::cell::RefCell;
use std::rc::Rc;

/// Счётчик обращений.
#[derive(Default)]
#[allow(dead_code)]
pub struct Counter {
    hits: RefCell<u32>,
}

impl Counter {
    /// Создаёт счётчик с нулём обращений.
    pub fn new() -> Self {
        Counter {
            hits: RefCell::new(0),
        }
    }

    /// Задача 1. Регистрирует обращение.
    pub fn hit(&self) {
        // TODO: *self.hits.borrow_mut() += 1;
        todo!()
    }

    /// Задача 1. Число обращений.
    pub fn hit_count(&self) -> u32 {
        // TODO: *self.hits.borrow()
        todo!()
    }
}

/// Список имён.
#[derive(Default)]
#[allow(dead_code)]
pub struct Names {
    inner: RefCell<Vec<String>>,
}

impl Names {
    /// Создаёт пустой список.
    pub fn new() -> Self {
        Names {
            inner: RefCell::new(Vec::new()),
        }
    }

    /// Задача 2. Добавляет имя.
    #[allow(unused_variables)]
    pub fn add(&self, name: &str) {
        // TODO: self.inner.borrow_mut().push(String::from(name));
        todo!()
    }

    /// Задача 2. Число имён.
    pub fn count(&self) -> usize {
        // TODO: self.inner.borrow().len()
        todo!()
    }

    /// Задача 2. Самое длинное имя.
    pub fn longest(&self) -> Option<String> {
        // TODO: заимствуйте список через borrow(), выберите самое длинное имя и клонируйте
        todo!()
    }
}

/// Задача 3. Удваивает значение, если оно никем не занято; иначе — `false`.
#[allow(unused_variables)]
pub fn safe_double(cell: &RefCell<i32>) -> bool {
    // TODO: match cell.try_borrow_mut() { … }
    todo!()
}

/// Задача 4. Добавляет число в общий список.
#[allow(unused_variables)]
pub fn push_shared(list: &Rc<RefCell<Vec<i32>>>, value: i32) {
    // TODO: list.borrow_mut().push(value);
    todo!()
}

/// Задача 4. Сумма чисел общего списка.
#[allow(unused_variables)]
pub fn sum_shared(list: &Rc<RefCell<Vec<i32>>>) -> i32 {
    // TODO: list.borrow().iter().sum()
    todo!()
}

/// Узел графа.
pub struct Node {
    pub name: String,
    pub neighbours: Vec<Rc<RefCell<Node>>>,
}

/// Задача 5 со звёздочкой. Связывает два узла в обе стороны.
#[allow(unused_variables)]
pub fn connect(first: &Rc<RefCell<Node>>, second: &Rc<RefCell<Node>>) {
    // TODO: добавить second соседом first, затем first соседом second
    todo!()
}

/// Задача 5 со звёздочкой. Число соседей узла.
#[allow(unused_variables)]
pub fn degree(node: &Rc<RefCell<Node>>) -> usize {
    // TODO: node.borrow().neighbours.len()
    todo!()
}

/// Задача 5 со звёздочкой. Имена соседей узла.
#[allow(unused_variables)]
pub fn neighbour_names(node: &Rc<RefCell<Node>>) -> Vec<String> {
    // TODO: для каждого соседа — его имя
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
