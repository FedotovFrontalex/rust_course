//! Задачи урока 7.5. `Weak<T>`.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Настройки, за которыми наблюдают.
pub struct Settings {
    pub host: String,
}

/// Задача 1. Слабая ссылка на настройки.
#[allow(unused_variables)]
pub fn make_observer(settings: &Rc<Settings>) -> Weak<Settings> {
    // TODO: Rc::downgrade(settings)
    todo!()
}

/// Задача 1. Живы ли ещё настройки.
#[allow(unused_variables)]
pub fn is_alive(observer: &Weak<Settings>) -> bool {
    // TODO: observer.upgrade().is_some()
    todo!()
}

/// Задача 2. Текст значения или «значение уничтожено».
#[allow(unused_variables)]
pub fn alive_text(observer: &Weak<String>) -> String {
    // TODO: match observer.upgrade() { … }
    todo!()
}

/// Узел дерева для задачи 3.
pub struct TreeNode {
    pub name: String,
    pub parent: RefCell<Weak<TreeNode>>,
}

/// Задача 3. Запоминает родителя узла — слабой ссылкой.
#[allow(unused_variables)]
pub fn set_parent(child: &Rc<TreeNode>, parent: &Rc<TreeNode>) {
    // TODO: *child.parent.borrow_mut() = Rc::downgrade(parent);
    todo!()
}

/// Задача 3. Имя родителя; `None`, если родителя нет или он уничтожен.
#[allow(unused_variables)]
pub fn parent_name(child: &Rc<TreeNode>) -> Option<String> {
    // TODO: child.parent.borrow().upgrade() и clone имени
    todo!()
}

/// Журнал для задачи 4.
pub struct Logger {
    pub name: String,
}

/// Задача 4. Имена живых журналов в порядке списка.
#[allow(unused_variables)]
pub fn alive_names(observers: &[Weak<Logger>]) -> Vec<String> {
    // TODO: iter(), filter_map с upgrade, collect
    todo!()
}

/// Элемент дерева для задачи 5.
pub struct Item {
    pub name: String,
    pub parent: RefCell<Weak<Item>>,
    pub children: RefCell<Vec<Rc<Item>>>,
}

/// Задача 5 со звёздочкой. Подключает потомка к родителю в обе стороны.
#[allow(unused_variables)]
pub fn attach(parent: &Rc<Item>, child: &Rc<Item>) {
    // TODO: слабая ссылка на родителя, сильная на потомка
    todo!()
}

/// Задача 5 со звёздочкой. Имена потомков.
#[allow(unused_variables)]
pub fn child_names(node: &Rc<Item>) -> Vec<String> {
    // TODO: node.children.borrow() и имена детей
    todo!()
}

/// Задача 5 со звёздочкой. Имя родителя или `None`.
#[allow(unused_variables)]
pub fn item_parent_name(node: &Rc<Item>) -> Option<String> {
    // TODO: node.parent.borrow().upgrade() и clone имени
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
