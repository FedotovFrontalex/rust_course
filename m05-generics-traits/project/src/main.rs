//! Менеджер задач: итоговый проект Уровня 1.
//!
//! Задачи хранятся в `HashMap` по номерам. Приоритет разбирается из текста
//! через `TryFrom`, сортировка написана один раз для всех типов с умением
//! `Prioritized`, отчёты — типажи-объекты, ошибки — своё перечисление.

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::ops::{Add, Index};
use std::process::ExitCode;

/// Приоритет задачи: от низкого к высокому.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    /// Название для печати и для файла.
    fn label(self) -> &'static str {
        match self {
            Priority::Low => "низкий",
            Priority::Medium => "обычный",
            Priority::High => "высокий",
        }
    }
}

impl TryFrom<&str> for Priority {
    type Error = ManagerError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        match text.trim().to_lowercase().as_str() {
            "низкий" => Ok(Priority::Low),
            "обычный" => Ok(Priority::Medium),
            "высокий" => Ok(Priority::High),
            _ => Err(ManagerError::UnknownPriority(String::from(text.trim()))),
        }
    }
}

/// Состояние задачи.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Status {
    Todo,
    Done,
}

/// Задача с номером, названием, приоритетом и метками.
#[derive(Debug, Clone)]
struct Task {
    id: u32,
    title: String,
    priority: Priority,
    status: Status,
    tags: HashSet<String>,
}

/// Всё, что может пойти не так в менеджере.
#[derive(Debug)]
enum ManagerError {
    EmptyTitle,
    TitleWithSemicolon,
    UnknownPriority(String),
    NotFound(u32),
    BadLine {
        line: usize,
    },
    Io(std::io::Error),
}

impl fmt::Display for ManagerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ManagerError::EmptyTitle => write!(f, "название задачи не может быть пустым"),
            ManagerError::TitleWithSemicolon => {
                write!(f, "название не может содержать знак ;")
            }
            ManagerError::UnknownPriority(text) => {
                write!(f, "неизвестный приоритет: «{}»", text)
            }
            ManagerError::NotFound(id) => write!(f, "задачи с номером {} нет", id),
            ManagerError::BadLine { line } => write!(f, "в строке {} нет знака ;", line),
            ManagerError::Io(error) => write!(f, "ошибка ввода-вывода: {}", error),
        }
    }
}

impl Error for ManagerError {
    /// Причина есть только у ошибки ввода-вывода.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ManagerError::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ManagerError {
    fn from(error: std::io::Error) -> Self {
        ManagerError::Io(error)
    }
}

/// Умение встать на своё место в списке.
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
struct Manager {
    tasks: HashMap<u32, Task>,
    next_id: u32,
}

impl Manager {
    fn new() -> Self {
        Manager {
            tasks: HashMap::new(),
            next_id: 1,
        }
    }

    /// Добавляет задачу и возвращает её номер.
    fn add(&mut self, title: &str, priority: Priority, tags: &[&str]) -> Result<u32, ManagerError> {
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
    fn len(&self) -> usize {
        self.tasks.len()
    }

    /// Отмечает задачу выполненной.
    fn complete(&mut self, id: u32) -> Result<(), ManagerError> {
        let Some(task) = self.tasks.get_mut(&id) else {
            return Err(ManagerError::NotFound(id));
        };
        task.status = Status::Done;
        Ok(())
    }

    /// Все задачи по порядку: важные раньше.
    fn sorted(&self) -> Vec<Task> {
        let mut tasks = Vec::new();
        for task in self.tasks.values() {
            tasks.push(task.clone());
        }
        sort_tasks(&mut tasks);
        tasks
    }

    /// Задачи с данной меткой — в том же порядке.
    fn with_tag(&self, tag: &str) -> Vec<Task> {
        let mut tasks = Vec::new();
        for task in self.sorted() {
            if task.tags.contains(tag) {
                tasks.push(task);
            }
        }
        tasks
    }

    /// Записывает задачи в файл: строка «название;приоритет» на задачу.
    fn save(&self, path: &str) -> Result<(), ManagerError> {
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
    fn load(path: &str) -> Result<Self, ManagerError> {
        let text = fs::read_to_string(path)?;
        let mut manager = Manager::new();
        let mut number = 1;
        for line in text.lines() {
            if line.trim().is_empty() {
                number += 1;
                continue;
            }
            let Some((title, label)) = line.split_once(';') else {
                return Err(ManagerError::BadLine { line: number });
            };
            let priority = Priority::try_from(label)?;
            manager.add(title, priority, &[])?;
            number += 1;
        }
        Ok(manager)
    }
}

impl Index<u32> for Manager {
    type Output = Task;

    /// Задача по номеру: `manager[3]`. Номера нет — паника.
    fn index(&self, id: u32) -> &Task {
        &self.tasks[&id]
    }
}

/// Отчёт о задачах. Общий вид задаёт метод по умолчанию.
trait Report {
    fn title(&self) -> String;

    fn lines(&self, manager: &Manager) -> Vec<String>;

    fn render(&self, manager: &Manager) -> String {
        let mut text = format!("== {} ==\n", self.title());
        for line in self.lines(manager) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    }
}

/// Простой список.
struct PlainReport;

impl Report for PlainReport {
    fn title(&self) -> String {
        String::from("Все задачи")
    }

    fn lines(&self, manager: &Manager) -> Vec<String> {
        let mut lines = Vec::new();
        for task in manager.sorted() {
            lines.push(format!(
                "#{} «{}» — {}",
                task.id,
                task.title,
                task.priority.label()
            ));
        }
        lines
    }
}

/// Чек-лист с отметками о выполнении.
struct ChecklistReport;

impl Report for ChecklistReport {
    fn title(&self) -> String {
        String::from("Чек-лист")
    }

    fn lines(&self, manager: &Manager) -> Vec<String> {
        let mut lines = Vec::new();
        for task in manager.sorted() {
            let mark = if task.status == Status::Done {
                "[x]"
            } else {
                "[ ]"
            };
            lines.push(format!("{} #{} {}", mark, task.id, task.title));
        }
        lines
    }
}

/// Сколько задач выполнено и сколько нет. Статистику можно складывать.
#[derive(Debug, Default)]
struct Stats {
    todo: u32,
    done: u32,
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

fn stats_of(tasks: &[Task]) -> Stats {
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

fn run() -> Result<(), Box<dyn Error>> {
    let mut manager = Manager::new();
    let planned = [
        ("Подготовить отчёт", "высокий", vec!["работа"]),
        ("Купить продукты", "низкий", vec!["дом"]),
        ("Позвонить врачу", "обычный", vec!["дом", "здоровье"]),
        ("Проверить тесты", "высокий", vec!["работа"]),
    ];
    for (title, label, tags) in planned {
        let priority = Priority::try_from(label)?;
        let id = manager.add(title, priority, &tags)?;
        println!(
            "Добавлена задача #{} с приоритетом «{}»",
            id,
            manager[id].priority.label()
        );
    }
    manager.complete(3)?;
    if manager[3].status == Status::Done {
        println!("Задача #3 выполнена");
    }
    println!();
    let reports: Vec<Box<dyn Report>> = vec![Box::new(PlainReport), Box::new(ChecklistReport)];
    for report in &reports {
        println!("{}", report.render(&manager));
    }
    let total = stats_of(&manager.with_tag("дом")) + stats_of(&manager.with_tag("работа"));
    println!(
        "По меткам «дом» и «работа»: не выполнено {}, выполнено {}",
        total.todo, total.done
    );
    manager.save("tasks.txt")?;
    let loaded = Manager::load("tasks.txt")?;
    println!("Из файла прочитано задач: {}", loaded.len());
    match loaded.complete(99) {
        Ok(()) => println!("Задача #99 выполнена"),
        Err(error) => println!("Ошибка: {}", error),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            println!("Ошибка: {}", error);
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let first = manager.add("Одно", Priority::Medium, &[]).expect("задача добавляется");
        let second = manager.add("Два", Priority::Medium, &[]).expect("задача добавляется");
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
    fn priority_is_parsed_from_text() {
        let high = Priority::try_from("Высокий").expect("разбирается");
        assert_eq!(high, Priority::High);
        let medium = Priority::try_from(" обычный ").expect("разбирается");
        assert_eq!(medium, Priority::Medium);
        let broken = Priority::try_from("срочно");
        assert!(matches!(broken, Err(ManagerError::UnknownPriority(_))));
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
        let path = std::env::temp_dir().join("rust-course-m05-manager.txt");
        let path = path.to_str().expect("путь — корректный UTF-8");
        manager.save(path).expect("файл записывается");
        let loaded = Manager::load(path).expect("файл читается");
        std::fs::remove_file(path).expect("временный файл удаляется");
        assert_eq!(loaded.len(), 3);
        assert_eq!(loaded[1].priority, Priority::High);
        assert_eq!(loaded[3].title, "Проверить тесты");
    }
}
