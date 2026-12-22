//! Эталонные решения задач урока 7.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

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
    /// Конструктор.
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

    /// Задача 1.
    pub fn depth(&self, index: usize) -> usize {
        let mut steps = 0;
        let mut current = self.departments.get(index);
        while let Some(department) = current {
            match department.parent {
                Some(parent) => {
                    steps += 1;
                    current = self.departments.get(parent);
                }
                None => break,
            }
        }
        steps
    }

    /// Задача 1.
    pub fn children_of(&self, index: usize) -> Vec<usize> {
        self.departments
            .iter()
            .enumerate()
            .filter(|(_, department)| department.parent == Some(index))
            .map(|(position, _)| position)
            .collect()
    }

    /// Задача 5 со звёздочкой.
    pub fn subtree_size(&self, index: usize) -> usize {
        let mut total = 1;
        for child in self.children_of(index) {
            total += self.subtree_size(child);
        }
        total
    }
}

/// Граф на списках смежности.
#[derive(Default)]
pub struct Graph {
    pub edges: Vec<Vec<usize>>,
}

impl Graph {
    /// Конструктор.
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

    /// Задача 2.
    pub fn degree(&self, node: usize) -> usize {
        self.edges[node].len()
    }

    /// Задача 2.
    pub fn are_adjacent(&self, first: usize, second: usize) -> bool {
        self.edges[first].contains(&second)
    }
}

/// Задача 3.
pub fn reachable_count(graph: &Graph, start: usize) -> usize {
    let mut visited = vec![false; graph.len()];
    let mut stack = vec![start];
    while let Some(node) = stack.pop() {
        if visited[node] {
            continue;
        }
        visited[node] = true;
        for next in &graph.edges[node] {
            if !visited[*next] {
                stack.push(*next);
            }
        }
    }
    let mut count = 0;
    for seen in visited {
        if seen {
            count += 1;
        }
    }
    count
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

/// Задача 4.
pub fn render_tree(item: &Rc<Item>, indent: usize) -> String {
    let mut text = format!("{}{}\n", "  ".repeat(indent), item.name);
    for child in item.children.borrow().iter() {
        text.push_str(&render_tree(child, indent + 1));
    }
    text
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
