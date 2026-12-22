//! Хранилище задач: добавление, сортировка, файлы и статистика.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::ops::{Add, Index};

use crate::error::ManagerError;
use crate::priority::Priority;
use crate::task::{Status, Task};

/// Умение встать на своё место в списке. Нужно только этому модулю.
trait Prioritized {
    fn priority(&self) -> Priority;

    /// По умолчанию: выше приоритет — раньше в списке.
    fn goes_before(&self, other: &Self) -> bool {
        self.priority() > other.priority()
    }
}

impl Prioritized for Task {
    fn priority(&self) -> Priority {
        self.priority
    }

    /// При равном приоритете раньше та задача, у которой меньше номер.
    fn goes_before(&self, other: &Self) -> bool {
        if self.priority() == other.priority() {
            self.id < other.id
        } else {
            self.priority() > other.priority()
        }
    }
}

/// Сортировка вставками: работает для любого типа с умением `Prioritized`.
fn sort_tasks<T: Prioritized>(items: &mut [T]) {
    for index in 1..items.len() {
        let mut position = index;
        while position > 0 && items[position].goes_before(&items[position - 1]) {
            items.swap(position - 1, position);
            position -= 1;
        }
    }
}

/// Хранилище задач.
#[derive(Debug)]
pub struct Manager {
    tasks: HashMap<u32, Task>,
    next_id: u32,
}

impl Manager {
    /// Создаёт пустое хранилище.
    pub fn new() -> Self {
        Manager {
            tasks: HashMap::new(),
            next_id: 1,
        }
    }

    /// Добавляет задачу и возвращает её номер.
    pub fn add(
        &mut self,
        title: &str,
        priority: Priority,
        tags: &[&str],
    ) -> Result<u32, ManagerError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(ManagerError::EmptyTitle);
        }
        if title.contains(';') {
            return Err(ManagerError::TitleWithSemicolon);
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut tag_set = HashSet::new();
        for tag in tags {
            tag_set.insert(String::from(*tag));
        }
        self.tasks.insert(
            id,
            Task {
                id,
                title: String::from(title),
                priority,
                status: Status::Todo,
                tags: tag_set,
            },
        );
        Ok(id)
    }

    /// Число задач.
    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    /// Пусто ли хранилище.
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Отмечает задачу выполненной.
    pub fn complete(&mut self, id: u32) -> Result<(), ManagerError> {
        let Some(task) = self.tasks.get_mut(&id) else {
            return Err(ManagerError::NotFound(id));
        };
        task.status = Status::Done;
        Ok(())
    }

    /// Все задачи по порядку: важные раньше.
    pub fn sorted(&self) -> Vec<Task> {
        let mut tasks = Vec::new();
        for task in self.tasks.values() {
            tasks.push(task.clone());
        }
        sort_tasks(&mut tasks);
        tasks
    }

    /// Задачи с данной меткой — в том же порядке.
    pub fn with_tag(&self, tag: &str) -> Vec<Task> {
        let mut tasks = Vec::new();
        for task in self.sorted() {
            if task.tags.contains(tag) {
                tasks.push(task);
            }
        }
        tasks
    }

    /// Записывает задачи в файл: строка «название;приоритет» на задачу.
    pub fn save(&self, path: &str) -> Result<(), ManagerError> {
        let mut lines = Vec::new();
        for task in self.sorted() {
            lines.push(format!("{};{}", task.title, task.priority.label()));
        }
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        fs::write(path, text)?;
        Ok(())
    }

    /// Читает задачи из файла. Ошибка в любой строке — отказ целиком.
    pub fn load(path: &str) -> Result<Self, ManagerError> {
        let text = fs::read_to_string(path)?;
        let mut manager = Manager::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            if line.trim().is_empty() {
                continue;
            }
            let Some((title, label)) = line.split_once(';') else {
                return Err(ManagerError::BadLine { line: number });
            };
            let priority = Priority::try_from(label)?;
            manager.add(title, priority, &[])?;
        }
        Ok(manager)
    }
}

impl Default for Manager {
    /// Пустое хранилище.
    fn default() -> Self {
        Manager::new()
    }
}

impl Index<u32> for Manager {
    type Output = Task;

    /// Задача по номеру: `manager[3]`. Номера нет — паника.
    fn index(&self, id: u32) -> &Task {
        &self.tasks[&id]
    }
}

/// Сколько задач выполнено и сколько нет. Статистику можно складывать.
#[derive(Debug, Default)]
pub struct Stats {
    /// Не выполнено.
    pub todo: u32,
    /// Выполнено.
    pub done: u32,
}

impl Add for Stats {
    type Output = Stats;

    fn add(self, rhs: Stats) -> Stats {
        Stats {
            todo: self.todo + rhs.todo,
            done: self.done + rhs.done,
        }
    }
}

/// Статистика по списку задач.
pub fn stats_of(tasks: &[Task]) -> Stats {
    let mut stats = Stats::default();
    for task in tasks {
        if task.status == Status::Done {
            stats.done += 1;
        } else {
            stats.todo += 1;
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Хранилище с тремя задачами для тестов.
    fn sample() -> Manager {
        let mut manager = Manager::new();
        manager
            .add("Подготовить отчёт", Priority::High, &["работа"])
            .expect("задача добавляется");
        manager
            .add("Купить продукты", Priority::Low, &["дом"])
            .expect("задача добавляется");
        manager
            .add("Проверить тесты", Priority::High, &["работа"])
            .expect("задача добавляется");
        manager
    }

    #[test]
    fn add_numbers_tasks_and_rejects_bad_titles() {
        let mut manager = Manager::new();
        let first = manager
            .add("Одно", Priority::Medium, &[])
            .expect("задача добавляется");
        let second = manager
            .add("Два", Priority::Medium, &[])
            .expect("задача добавляется");
        assert_eq!(first, 1);
        assert_eq!(second, 2);
        let empty = manager.add("   ", Priority::Medium, &[]);
        assert!(matches!(empty, Err(ManagerError::EmptyTitle)));
        let broken = manager.add("а;б", Priority::Medium, &[]);
        assert!(matches!(broken, Err(ManagerError::TitleWithSemicolon)));
    }

    #[test]
    fn sort_puts_important_first_and_keeps_numbers() {
        let tasks = sample().sorted();
        assert_eq!(tasks[0].id, 1);
        assert_eq!(tasks[1].id, 3);
        assert_eq!(tasks[2].id, 2);
    }

    #[test]
    fn complete_changes_status_and_reports_missing() {
        let mut manager = sample();
        manager.complete(3).expect("задача есть");
        assert_eq!(manager[3].status, Status::Done);
        let missing = manager.complete(99);
        assert!(matches!(missing, Err(ManagerError::NotFound(99))));
    }

    #[test]
    fn with_tag_selects_tasks() {
        let tasks = sample().with_tag("работа");
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].title, "Подготовить отчёт");
        assert!(sample().with_tag("нет такой метки").is_empty());
    }

    #[test]
    fn stats_add_up() {
        let mut manager = sample();
        manager.complete(2).expect("задача есть");
        let home = stats_of(&manager.with_tag("дом"));
        let work = stats_of(&manager.with_tag("работа"));
        let total = home + work;
        assert_eq!(total.done, 1);
        assert_eq!(total.todo, 2);
    }

    #[test]
    fn save_and_load_keep_tasks() {
        let manager = sample();
        let path = std::env::temp_dir().join("rust-course-m08-manager.txt");
        let path = path.to_str().expect("путь — корректный UTF-8");
        manager.save(path).expect("файл записывается");
        let loaded = Manager::load(path).expect("файл читается");
        std::fs::remove_file(path).expect("временный файл удаляется");
        assert_eq!(loaded.len(), 3);
        assert_eq!(loaded[1].priority, Priority::High);
        assert_eq!(loaded[3].title, "Проверить тесты");
    }

    #[test]
    fn bad_file_lines_are_reported() {
        let path = std::env::temp_dir().join("rust-course-m08-bad.txt");
        let path = path.to_str().expect("путь — корректный UTF-8");
        std::fs::write(path, "Отчёт;высокий\nстрока без разделителя\n")
            .expect("файл записывается");
        let error = Manager::load(path).err().expect("файл с ошибкой не читается");
        std::fs::remove_file(path).expect("временный файл удаляется");
        assert_eq!(error.to_string(), "в строке 2 нет знака ;");
    }
}
