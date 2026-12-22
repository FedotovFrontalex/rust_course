//! Задачи урока 7.7. Структуры данных.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Подразделение компании.
pub struct Department {
    pub name: String,
    pub parent: Option<usize>,
}

/// Компания: все подразделения в одном векторе.
#[derive(Default)]
pub struct Company {
    pub departments: Vec<Department>,
}

impl Company {
    /// Создаёт пустую компанию.
    pub fn new() -> Self {
        Company {
            departments: Vec::new(),
        }
    }

    /// Добавляет подразделение и возвращает его индекс.
    pub fn add(&mut self, name: &str, parent: Option<usize>) -> usize {
        self.departments.push(Department {
            name: String::from(name),
            parent,
        });
        self.departments.len() - 1
    }

    /// Задача 1. Глубина подразделения: 0 у самого верхнего.
    #[allow(unused_variables)]
    pub fn depth(&self, index: usize) -> usize {
        // TODO: цикл по полю parent, счётчик шагов
        todo!()
    }

    /// Задача 1. Индексы непосредственных подчинённых — по возрастанию.
    #[allow(unused_variables)]
    pub fn children_of(&self, index: usize) -> Vec<usize> {
        // TODO: iter().enumerate(), filter по полю parent, map на индекс
        todo!()
    }

    /// Задача 5 со звёздочкой. Число подразделений в поддереве, включая само.
    #[allow(unused_variables)]
    pub fn subtree_size(&self, index: usize) -> usize {
        // TODO: единица плюс сумма по детям из children_of
        todo!()
    }
}

/// Граф на списках смежности.
#[derive(Default)]
pub struct Graph {
    pub edges: Vec<Vec<usize>>,
}

impl Graph {
    /// Создаёт граф без узлов.
    pub fn new() -> Self {
        Graph { edges: Vec::new() }
    }

    /// Число узлов.
    pub fn len(&self) -> usize {
        self.edges.len()
    }

    /// Проверяет, пуст ли граф.
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    /// Добавляет узел без рёбер и возвращает его номер.
    pub fn add_node(&mut self) -> usize {
        self.edges.push(Vec::new());
        self.edges.len() - 1
    }

    /// Соединяет два узла ребром в обе стороны.
    pub fn connect(&mut self, first: usize, second: usize) {
        self.edges[first].push(second);
        self.edges[second].push(first);
    }

    /// Задача 2. Число соседей узла.
    #[allow(unused_variables)]
    pub fn degree(&self, node: usize) -> usize {
        // TODO: длина списка соседей
        todo!()
    }

    /// Задача 2. Соединены ли два узла ребром.
    #[allow(unused_variables)]
    pub fn are_adjacent(&self, first: usize, second: usize) -> bool {
        // TODO: contains(&second) для списка соседей узла first
        todo!()
    }
}

/// Задача 3. Сколько узлов достижимо из данного, включая его самого.
#[allow(unused_variables)]
pub fn reachable_count(graph: &Graph, start: usize) -> usize {
    // TODO: стек узлов и вектор посещённых
    todo!()
}

/// Элемент дерева с общими ссылками.
pub struct Item {
    pub name: String,
    pub parent: RefCell<Weak<Item>>,
    pub children: RefCell<Vec<Rc<Item>>>,
}

/// Создаёт элемент без родителя и детей.
pub fn item(name: &str) -> Rc<Item> {
    Rc::new(Item {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Подключает потомка к родителю.
pub fn attach(parent: &Rc<Item>, child: &Rc<Item>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Задача 4. Дерево в виде текста с отступами: два пробела на уровень.
#[allow(unused_variables)]
pub fn render_tree(item: &Rc<Item>, indent: usize) -> String {
    // TODO: строка с отступом и именем, затем рекурсия по детям
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
