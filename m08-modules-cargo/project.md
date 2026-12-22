# Проект модуля 8. «Менеджер задач»

**Модуль:** 8. Модули, крейты и Cargo · **Проект**  
**Предыдущий урок:** [8.6. Выбор зависимостей](06-choosing.md) · **Дальше:** [Экзамен по модулю 8](exam.md)

## Постановка

В Модуле 5 вы написали «Менеджер задач» одним файлом: логика, отчёты, файлы и диалог — всё в `main.rs` на пятьсот строк. Проект этого модуля делает из него настоящий проект: рабочее пространство из библиотеки `task-core` и программы `task-cli`. Поведение не меняется — меняется устройство.

Проект собирает вместе всё пройденное в модуле:

- модули и дерево модулей (урок 8.1);
- модули в отдельных файлах, видимость и реэкспорт (урок 8.2);
- библиотека и программа в одном пакете, имя крейта (урок 8.3);
- workspace: члены, зависимость по пути и общие настройки (урок 8.5);
- структура проекта, готовая к документации и интеграционным тестам (урок 8.6).

Главная идея проекта: **граница между библиотекой и программой.** Библиотека не читает аргументы и ничего не печатает — её удобно тестировать и использовать повторно. Программа — тонкий слой: сценарий, печать, код завершения. Всё, что лежит на границе, объявлено `pub`; всё остальное закрыто внутри модулей.

## Что понадобится

Уроки 8.1–8.6 и проект Модуля 5: логика задач, приоритетов и отчётов взята оттуда почти без изменений. Незнакомое одно — интеграционный тест в папке `tests/`: тест, который подключает библиотеку снаружи, как это сделает её пользователь. Подробно о них — в Модуле 10.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создаём workspace

```console
$ cd C:\projects
$ mkdir task_manager
$ cd task_manager
$ cargo new task-core --lib
    Creating library package
$ cargo new task-cli
    Creating binary (application) package
```

Корневой `Cargo.toml` напишите вручную. Он описывает пространство и общие настройки:

**Файл `Cargo.toml`**

```toml
[workspace]
members = ["task-core", "task-cli"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
```

Пакеты-члены наследуют версию и edition из корня, а программа зависит от библиотеки по пути:

**Файл `task-core/Cargo.toml`**

```toml
[package]
name = "task-core"
version.workspace = true
edition.workspace = true

[dependencies]
```

**Файл `task-cli/Cargo.toml`**

```toml
[package]
name = "task-cli"
version.workspace = true
edition.workspace = true

[dependencies]
task-core = { path = "../task-core" }
```

С этого момента команды выполняют из папки `task_manager`: `cargo build -p task-core`, `cargo test --workspace`, `cargo run -p task-cli`.

## Этап 2. Библиотека `task-core`: план

Логика делится на пять модулей — по файлу на каждый:

```text
task-core
|-- Cargo.toml
`-- src
    |-- lib.rs        корень крейта: объявления модулей и реэкспорт
    |-- error.rs      ошибка менеджера
    |-- priority.rs   приоритет и его разбор из текста
    |-- task.rs       задача и её состояние
    |-- manager.rs    хранилище, сортировка, файлы, статистика
    `-- report.rs     отчёты
```

Корень крейта короткий: пять закрытых модулей и список того, что показывается наружу.

**Файл `task-core/src/lib.rs`**

```rust,ignore
//! Ядро «Менеджера задач»: задачи, приоритеты, хранилище и отчёты.
//!
//! Библиотека не читает аргументы и ничего не печатает на экран — этим
//! занимается программа `task-cli`. Здесь только логика, которую удобно
//! тестировать и использовать повторно.
//!
//! Наружу показаны типы и функции из корня крейта: `Manager`, `Priority`,
//! `Task`, отчёты и ошибка. Внутренние модули закрыты.

mod error;
mod manager;
mod priority;
mod report;
mod task;

pub use error::ManagerError;
pub use manager::{Manager, Stats, stats_of};
pub use priority::Priority;
pub use report::{ChecklistReport, PlainReport, Report};
pub use task::{Status, Task};
```

Разберите строку за строкой:

- `mod error;` — подключение файла, как в уроке 8.2. Все пять модулей закрытые: снаружи крейта путей `task_core::manager` не существует.
- `pub use manager::{Manager, Stats, stats_of};` — реэкспорт. Пользователь пишет `use task_core::Manager;` и не знает, в каком файле лежит хранилище.
- Типаж `Prioritized`, функция `sort_tasks` и внутреннее устройство `Manager` остались закрыты внутри своих модулей.

## Этап 3. Ошибки и приоритеты

Ошибка менеджера — та же, что в Модуле 5, но теперь у неё собственный файл. Перечисление, `Display`, `Error` и `From` для ошибки ввода-вывода — вместе, потому что они описывают одно.

**Файл `task-core/src/error.rs`**

```rust,ignore
//! Ошибки менеджера задач.

use std::error::Error;
use std::fmt;

/// Всё, что может пойти не так в менеджере.
#[derive(Debug)]
pub enum ManagerError {
    /// Название задачи пустое.
    EmptyTitle,
    /// В названии есть знак `;` — он разделитель в файле.
    TitleWithSemicolon,
    /// Неизвестный приоритет.
    UnknownPriority(String),
    /// Задачи с таким номером нет.
    NotFound(u32),
    /// В строке файла нет знака `;`.
    BadLine {
        /// Номер строки.
        line: usize,
    },
    /// Ошибка ввода-вывода при работе с файлом.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_written_in_russian() {
        let empty = ManagerError::EmptyTitle.to_string();
        assert_eq!(empty, "название задачи не может быть пустым");
        let missing = ManagerError::NotFound(7).to_string();
        assert_eq!(missing, "задачи с номером 7 нет");
        let broken = ManagerError::BadLine { line: 2 }.to_string();
        assert_eq!(broken, "в строке 2 нет знака ;");
    }
}
```

Приоритет лежит в соседнем модуле и пользуется ошибкой через путь от корня крейта:

**Файл `task-core/src/priority.rs`**

```rust,ignore
//! Приоритет задачи: перечисление, название и разбор из текста.

use crate::error::ManagerError;

/// Приоритет задачи: от низкого к высокому.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// Низкий.
    Low,
    /// Обычный.
    Medium,
    /// Высокий.
    High,
}

impl Priority {
    /// Название для печати и для файла.
    pub fn label(self) -> &'static str {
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn labels_match_the_file_format() {
        assert_eq!(Priority::Low.label(), "низкий");
        assert_eq!(Priority::Medium.label(), "обычный");
        assert_eq!(Priority::High.label(), "высокий");
    }
}
```

- `use crate::error::ManagerError;` — абсолютный путь из урока 8.1. Относительный `super::error::…` тоже работал бы, но абсолютный не зависит от того, где лежит модуль.
- `pub enum Priority`, `pub fn label`, реализация `TryFrom<&str>` — открытые: ими пользуется и программа, и файл.
- Тесты переехали в свой модуль и видят закрытые элементы через `use super::*;`.

## Этап 4. Задача и хранилище

Типы данных — отдельно от логики: в `task.rs` только перечисление состояния и структура задачи.

**Файл `task-core/src/task.rs`**

```rust,ignore
//! Задача и её состояние.

use std::collections::HashSet;

use crate::priority::Priority;

/// Состояние задачи.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    /// Ещё не сделана.
    Todo,
    /// Выполнена.
    Done,
}

/// Задача с номером, названием, приоритетом и метками.
#[derive(Debug, Clone)]
pub struct Task {
    /// Номер: выдаётся по порядку, начиная с 1.
    pub id: u32,
    /// Название.
    pub title: String,
    /// Приоритет.
    pub priority: Priority,
    /// Состояние.
    pub status: Status,
    /// Метки.
    pub tags: HashSet<String>,
}
```

Поля структуры открытые: отчёты и программа читают номер, название и приоритет, а изменяет задачу только хранилище.

Самый большой модуль — `manager.rs`. Он остался таким, как в Модуле 5, с тремя изменениями под библиотеку.

**Файл `task-core/src/manager.rs`**

```rust,ignore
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
```

- Импорты идут из соседних модулей: `use crate::error::ManagerError;` и остальные. В одном файле они были не нужны.
- Появились `impl Default for Manager` и метод `is_empty`. Для программы это мелочь, для библиотеки — правила хорошего тона: раз есть `new`, ждут и `Default`; раз есть `len`, ждут и `is_empty`. Линтер `clippy` напомнит об этом сам.
- Тесты лежат в конце файла и проверяют тот модуль, в котором находятся.

## Этап 5. Отчёты

Типаж `Report` и два отчёта — третий большой кусок Модуля 5. Вида они не изменили; изменились пути: `Manager` и `Status` приходят из соседних модулей.

**Файл `task-core/src/report.rs`**

```rust,ignore
//! Отчёты о задачах: общий типаж и два готовых отчёта.

use crate::manager::Manager;
use crate::task::Status;

/// Отчёт о задачах. Общий вид задаёт метод по умолчанию.
pub trait Report {
    /// Заголовок отчёта.
    fn title(&self) -> String;

    /// Строки отчёта по задачам менеджера.
    fn lines(&self, manager: &Manager) -> Vec<String>;

    /// Готовый текст отчёта: заголовок и строки.
    fn render(&self, manager: &Manager) -> String {
        let mut text = format!("== {} ==\n", self.title());
        for line in self.lines(manager) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    }
}

/// Простой список задач.
pub struct PlainReport;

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
pub struct ChecklistReport;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::Priority;

    /// Менеджер с двумя задачами.
    fn sample() -> Manager {
        let mut manager = Manager::new();
        manager
            .add("Отчёт", Priority::High, &["работа"])
            .expect("задача добавляется");
        manager
            .add("Продукты", Priority::Low, &["дом"])
            .expect("задача добавляется");
        manager
    }

    #[test]
    fn plain_report_lists_titles() {
        let text = PlainReport.render(&sample());
        assert_eq!(
            text,
            "== Все задачи ==\n#1 «Отчёт» — высокий\n#2 «Продукты» — низкий\n"
        );
    }

    #[test]
    fn checklist_marks_done_tasks() {
        let mut manager = sample();
        manager.complete(2).expect("задача есть");
        let text = ChecklistReport.render(&manager);
        assert_eq!(text, "== Чек-лист ==\n[ ] #1 Отчёт\n[x] #2 Продукты\n");
    }

    #[test]
    fn empty_manager_gives_only_a_title() {
        let manager = Manager::new();
        assert_eq!(PlainReport.render(&manager), "== Все задачи ==\n");
    }
}
```

В тестах этого файла видно, как потомок модуля добирается до закрытого модуля крейта: `use crate::priority::Priority;` работает внутри библиотеки, но недоступен снаружи — приоритет пользователь получает через реэкспорт из корня.

## Этап 6. Программа `task-cli`

Программа короче всех: сценарий, печать и код завершения. Логики здесь нет.

**Файл `task-cli/src/main.rs`**

```rust,ignore
//! «Менеджер задач»: программа командной строки поверх библиотеки `task-core`.
//!
//! Вся логика — в библиотеке. Здесь только сценарий работы с пользователем:
//! добавить задачи, напечатать отчёты, сохранить и прочитать файл.

use std::error::Error;
use std::process::ExitCode;

use task_core::{ChecklistReport, Manager, PlainReport, Priority, Report};

/// Сценарий демонстрации. Любая ошибка возвращается в `main`.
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
    println!("Задача #3 выполнена");
    println!();
    let reports: Vec<Box<dyn Report>> = vec![Box::new(PlainReport), Box::new(ChecklistReport)];
    for report in &reports {
        println!("{}", report.render(&manager));
    }
    let home = task_core::stats_of(&manager.with_tag("дом"));
    let work = task_core::stats_of(&manager.with_tag("работа"));
    let total = home + work;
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
```

Программа видит только то, что библиотека показывает наружу:

- `use task_core::{ChecklistReport, Manager, PlainReport, Priority, Report};` — пять имён из реэкспортов корня. К внутренним модулям программа обратиться не могла бы, даже если бы хотела.
- Ошибки не обрабатываются по месту: `?` передает их вверх, а `main` печатает и возвращает код 1.
- Вся работа с консолью — `println!`. Если завтра появится графический интерфейс, он напишет свой сценарий на той же библиотеке.

Запуск из корня пространства:

```console
$ cargo run -p task-cli
   Compiling task-core v0.1.0 (C:\projects\task_manager\task-core)
   Compiling task-cli v0.1.0 (C:\projects\task_manager\task-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s
     Running `target\debug\task-cli.exe`
Добавлена задача #1 с приоритетом «высокий»
Добавлена задача #2 с приоритетом «низкий»
Добавлена задача #3 с приоритетом «обычный»
Добавлена задача #4 с приоритетом «высокий»
Задача #3 выполнена

== Все задачи ==
#1 «Подготовить отчёт» — высокий
#4 «Проверить тесты» — высокий
#3 «Позвонить врачу» — обычный
#2 «Купить продукты» — низкий
== Чек-лист ==
[ ] #1 Подготовить отчёт
[ ] #4 Проверить тесты
[x] #3 Позвонить врачу
[ ] #2 Купить продукты
По меткам «дом» и «работа»: не выполнено 3, выполнено 1
Из файла прочитано задач: 4
Ошибка: задачи с номером 99 нет
```

Вывод повторяет вывод проекта Модуля 5. Зато в первых строках видно новое: собираются два крейта, и первым — библиотека.

## Этап 7. Проверка снаружи

Тесты внутри модулей видят всё. Но пользователь библиотеки видит только реэкспорты — и хорошо бы проверить, что этого достаточно. Для этого служит папка `tests/`: каждый её файл — отдельный крейт, который подключает библиотеку по имени, как чужую.

**Файл `task-core/tests/public_api.rs`**

```rust,ignore
//! Пользовательский взгляд на библиотеку: только то, что доступно снаружи.

use task_core::{ChecklistReport, Manager, PlainReport, Priority, Report};

#[test]
fn reports_are_available_from_the_crate_root() {
    let mut manager = Manager::new();
    manager
        .add("Подготовить отчёт", Priority::High, &["работа"])
        .expect("задача добавляется");
    manager
        .add("Купить продукты", Priority::Low, &["дом"])
        .expect("задача добавляется");
    let reports: Vec<Box<dyn Report>> = vec![Box::new(PlainReport), Box::new(ChecklistReport)];
    let plain = reports[0].render(&manager);
    assert!(plain.starts_with("== Все задачи =="));
    assert!(plain.contains("#2 «Купить продукты» — низкий"));
    let checklist = reports[1].render(&manager);
    assert!(checklist.contains("[ ] #1 Подготовить отчёт"));
}

#[test]
fn errors_are_available_from_the_crate_root() {
    let mut manager = Manager::new();
    let broken = manager.add("а;б", Priority::Medium, &[]);
    assert!(broken.is_err());
    assert!(manager.is_empty());
}
```

Если случайно закрыть `Manager` или забыть реэкспортировать `Report`, внутренние тесты этого не заметят, а интеграционный тест не скомпилируется.

## Финальная проверка

Команды выполняются из корня пространства:

```console
$ cargo fmt --all
$ cargo clippy --workspace --all-targets -- -D warnings
$ cargo test --workspace
$ cargo run -p task-cli
```

Флаг `--all` у форматирования и `--workspace` у сборки с тестами означают одно: команда применяется ко всем членам пространства. Флаг `--all-targets` добавляет тесты к проверке линтера.

Проект засчитан, если тесты проходят, замечаний нет, вывод совпадает с приведённым на этапе 6. Проверьте руками:

- граница крейта: добавьте в `task-cli` строку `use task_core::manager::Manager;` — ошибка E0603, модуль закрыт;
- реэкспорт: уберите `Report` из списка реэкспорта в `lib.rs` — интеграционный тест не компилируется, импорт не разрешается;
- общая настройка: поменяйте `version` в `[workspace.package]` на `0.2.0` и выполните `cargo build` — строка `Compiling` покажет новую версию у обоих членов;
- дерево: `cargo tree -p task-cli --charset ascii` показывает библиотеку со звёздочкой;
- один член: `cargo test -p task-core` запускает только тесты библиотеки — пятнадцать штук.

## Справочная реализация

Готовый проект — в папке `project/`. Тестов пятнадцать: сообщения ошибок, разбор приоритета и подписи к нему, добавление задач с отказами, сортировка, выполнение, выбор по метке, статистика, чтение и запись файла, отказ на плохой строке, три проверки отчётов и два интеграционных теста. Прочитайте их: тесты описывают правила, о которых шла речь на этапах.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Workspace в книге | [Книга, гл. 14.3](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html) ([перевод](https://doc.rust-lang.ru/book/ch14-03-cargo-workspaces.html)) |
| Модули в разных файлах | [Книга, гл. 7.5](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html) ([перевод](https://doc.rust-lang.ru/book/ch07-05-separating-modules-into-different-files.html)) |
| Пространство и цели пакета | [Справочник Cargo: workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html) · [цели пакета](https://doc.rust-lang.org/cargo/reference/cargo-targets.html) |
| Команды проекта | [`cargo new`](https://doc.rust-lang.org/cargo/commands/cargo-new.html) · [`cargo build`](https://doc.rust-lang.org/cargo/commands/cargo-build.html) · [`cargo test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html) · [`cargo run`](https://doc.rust-lang.org/cargo/commands/cargo-run.html) |

## Задания для самостоятельного расширения

1. **Отчёт по метке.** Напишите третий отчёт — только задачи с заданной меткой — в отдельном файле `tag_report.rs`. Подсказка: реализуйте `Report` для новой структуры, подключите модуль в `lib.rs` и добавьте реэкспорт.
2. **Путь из аргумента.** Пусть программа принимает имя файла первым аргументом, а без него работает как сейчас. Если файл существует, задачи читаются из него.
3. **Третий член.** Добавьте `task-import` — программу, которая читает файл задач и печатает число задач по каждой метке. Зависимость та же, что у `task-cli`.
4. **Интеграционный тест файла.** В папке `tests/` напишите тест: сохраните задачи во временный файл, прочитайте его и сравните номера задач.
5. **Документация.** Добавьте в комментарии `///` публичных функций разделы `# Examples` с примерами. Проверьте, что примеры работают: `cargo test -p task-core`.
