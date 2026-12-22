# Проект модуля 5. «Менеджер задач»

**Модуль:** 5. Дженерики и типажи · **Проект**  
**Предыдущий урок:** [5.7. Перегрузка операторов](07-operator-overloading.md) · **Дальше:** [Экзамен по модулю 5](exam.md)

## Постановка

Менеджер задач хранит задачи с номерами, названиями, приоритетами и метками. Программа добавляет задачи, разбирая приоритет из текста, отмечает задачи выполненными, печатает два отчёта — список и чек-лист, — считает статистику по меткам и сохраняет задачи в файл, а затем читает их обратно.

Проект закрывает Уровень 1 и собирает вместе всё пройденное:

- типы: структуры и перечисления с производными типажами (Модуль 3);
- коллекции: `HashMap` для хранения, `HashSet` для меток (Модуль 4);
- обобщённая функция сортировки с ограничением-типажом (уроки 5.1 и 5.2);
- метод по умолчанию и его переопределение (урок 5.2);
- `Display`, `Default` и `TryFrom` (уроки 5.3 и 5.4);
- типажи-объекты для отчётов (урок 5.5);
- собственная ошибка: `Display`, `Error`, `source`, `From` для `?` (урок 5.6);
- перегрузка `+` и `[]` (урок 5.7);
- файлы и `ExitCode` (уроки 4.6 и 4.7).

Главная идея проекта: **каждое правило написано один раз и живёт в своём типе.** Сортировка ничего не знает о задачах, отчёты — о деталях хранения, а ошибки превращаются в понятный текст в одном месте.

## Что понадобится

Уроки 5.1–5.7 и проект Модуля 4. Новых приёмов нет: проект собран из того, что вы уже видели.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new task_manager
$ cd task_manager
```

Внешних библиотек не нужно. В начале файла соберутся импорты из всех этапов:

```rust,ignore
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::ops::{Add, Index};
use std::process::ExitCode;
```

## Этап 2. Приоритет: сравнение и разбор из текста

Приоритет — перечисление из трёх вариантов. Порядок вариантов — от низкого к высокому — используется дважды: при сравнении и при выводе.

```rust,ignore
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
```

- Атрибут `derive(PartialOrd, Ord)` даёт перечислению порядок «как объявлены варианты» (урок 5.3): `Low` меньше `Medium`, тот меньше `High`. Поэтому сравнение `self.priority() > other.priority()` означает «важнее».
- `label` возвращает текст для людей — один метод обслуживает и печать, и файл.
- Реализация `TryFrom<&str>` превращает текст в приоритет и не допускает незнакомых слов: «срочно» — отказ с сообщением. Регистр и лишние пробелы не мешают: перед сравнением текст приводится к нижнему регистру и очищается.

## Этап 3. Ошибка менеджера

Всё, что может пойти не так, собрано в одном перечислении. Каждый вариант хранит свои подробности:

```rust,ignore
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
```

- `Display` переводит каждый вариант в понятное предложение. Где бы ни случилась ошибка, её печать даст осмысленный текст.
- `source` показывает причину: у варианта `Io` это исходная ошибка ввода-вывода.
- `From<std::io::Error>` научит `?` заворачивать ошибки чтения и записи файлов в вариант `Io` — эта пара появится на этапе 8.

## Этап 4. Одно умение — одна сортировка

Сортировка не должна знать, что такое задача. Ей достаточно обещания: «эти значения умеют сравниваться по важности». Обещание даёт типаж `Prioritized`:

```rust,ignore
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
```

- Типаж требует один метод, `priority`, и предлагает второй с телом по умолчанию (урок 5.2).
- Для `Task` второй метод переопределён: при равном приоритете раньше встаёт задача с меньшим номером. Без этого правила порядок задач с одинаковым приоритетом зависел бы от порядка обхода `HashMap`, а он не обещан.
- Сортировка вставками — та же, что в проекте Модуля 3, но теперь обобщённая: `T: Prioritized` вместо конкретного типа. Любой тип, реализовавший `Prioritized`, получает сортировку даром.

## Этап 5. Хранилище

Задача и её состояние:

```rust,ignore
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
```

Метки — множество: одна и та же метка не сохраняется дважды. `Clone` понадобится, чтобы готовить сортированные копии задач.

Хранилище — отображение «номер — задача» и счётчик номеров:

```rust,ignore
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
```

- Метод `add` — граница программы. Он проверяет название и отказывает через `Result`; в остальном коде можно полагаться на то, что пустых названий нет. Знак `;` запрещён, потому что файл хранит записи в виде «название;приоритет».
- Номера выдаются по порядку: счётчик `next_id` растёт с каждой задачей.
- Метки приходят срезом `&[&str]`, а складываются в `HashSet<String>`: хранилище владеет своими строками.
- `complete` находит задачу по номеру через изменяемую ссылку `get_mut`; нет задачи — отказ с её номером.

## Этап 6. Порядок, метки и квадратные скобки

Хранилище готовит отсортированные копии задач — так порядок обхода `HashMap` перестаёт влиять на вывод:

```rust,ignore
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
```

`sorted` собирает копии и раскладывает их обобщённой сортировкой из этапа 4. `with_tag` отбирает из отсортированного списка задачи с нужной меткой: у `HashSet` есть метод `contains`, и строка ищется без копирования.

Обращение к задаче по номеру записывается квадратными скобками — как индекс в массиве:

```rust,ignore
impl Index<u32> for Manager {
    type Output = Task;

    /// Задача по номеру: `manager[3]`. Номера нет — паника.
    fn index(&self, id: u32) -> &Task {
        &self.tasks[&id]
    }
}
```

Типаж `Index` (урок 5.7) вызывается автоматически при записи `manager[3]`. Если номера нет, происходит паника — как при выходе за границу вектора. Поэтому скобки используют, когда номер точно есть; когда возможен отказ, пишут метод с `Result`, как `complete`.

## Этап 7. Отчёты — типажи-объекты

Два отчёта устроены одинаково: заголовок и список строк. Общий вид описывает типаж, а заголовок и строки задаёт каждая реализация:

```rust,ignore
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
```

- Метод `render` написан один раз и достаётся обоим отчётам.
- `PlainReport` и `ChecklistReport` — структуры без полей: всё, что им нужно, приходит аргументом `manager`.
- Оба типа разные, а хранить их нужно в одном списке. Поэтому список составляется из типажей-объектов: `Vec<Box<dyn Report>>` (урок 5.5). В цикле каждый отчёт вызывается через таблицу методов, и добавление третьего отчёта не меняет ни одну строку цикла.

## Этап 8. Статистика и файлы

Статистика — два счётчика, которые умеют складываться:

```rust,ignore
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
```

`derive(Default)` даёт нулевую статистику — с неё начинается подсчёт. Реализация `Add` (урок 5.7) позволяет складывать статистику по разным меткам знаком «плюс».

Сохранение и чтение повторяют проект Модуля 4, но ошибки теперь свои:

```rust,ignore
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
```

- Файл пишется в отсортированном порядке: важные задачи — в начале.
- Сравните с проектом Модуля 4: там после чтения файла стоял `map_err`, а здесь — один знак `?`. Работает он благодаря `From<std::io::Error>` из этапа 3.
- Разбор приоритета возвращает ту же ошибку, что и метод `add`, поэтому оба вызова тоже обходятся `?`. Текст каждого отказа готов: `Display` из этапа 3.

## Этап 9. Главная функция

```rust,ignore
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
```

- Вся работа вынесена в `run`, а `main` только превращает результат в код завершения (урок 5.6, пример 3).
- Знаки `?` в `run` проходят все ошибки менеджера: для `Box<dyn Error>` превращение уже есть.
- Задача с номером 99 не существует — это показано намеренно. Отказ обрабатывается на месте, через `match`, и программа печатает сообщение из `Display`, не останавливаясь.

## Этап 10. Программа целиком

```rust,ignore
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
```

Один запуск программы:

```text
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

Задачи с высоким приоритетом стоят первыми и упорядочены по номерам — так сработало переопределение `goes_before`. Из файла прочитаны четыре задачи: статус в файл не сохраняется, поэтому «Позвонить врачу» загружена невыполненной.

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo test
$ cargo run
```

Проект засчитан, если отчёты печатаются в правильном порядке, файл сохраняется и читается, тесты проходят, замечаний нет. Проверьте руками:

- заглавные буквы и пробелы в приоритете: замените «высокий» на « Высокий » — разбор сработает;
- незнакомый приоритет: замените на «срочно» — программа завершится с сообщением и кодом 1;
- пустое название — отказ `EmptyTitle`;
- файл с плохой строкой: запишите в `tasks.txt` строку без знака `;` — `load` сообщит номер строки.

## Справочная реализация

Готовый проект — в папке `project/`. Написаны семь тестов: нумерация задач и отказ на плохое название, порядок сортировки, отметка выполнения и отказ для отсутствующего номера, выборка по метке, разбор приоритета из текста, сложение статистики и круг «сохранил — загрузил». Прочитайте их: тесты описывают правила, о которых шла речь на этапах.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Типажи — в книге | [Книга, гл. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) ([перевод](https://doc.rust-lang.ru/book/ch10-02-traits.html)) · [Книга, гл. 17.2](https://doc.rust-lang.org/book/ch17-02-trait-objects.html) ([перевод](https://doc.rust-lang.ru/book/ch17-02-trait-objects.html)) |
| Ошибки | [Книга, гл. 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) ([перевод](https://doc.rust-lang.ru/book/ch09-02-recoverable-errors-with-result.html)) · [std: `Error`](https://doc.rust-lang.org/std/error/trait.Error.html) |
| Коллекции | [std: `HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) · [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) |
| Преобразования и операторы | [std: `TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) · [`Add`](https://doc.rust-lang.org/std/ops/trait.Add.html) · [`Index`](https://doc.rust-lang.org/std/ops/trait.Index.html) |
| Файлы и коды завершения | [std: `fs::write`](https://doc.rust-lang.org/std/fs/fn.write.html) · [`read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) |

## Задания для самостоятельного расширения

1. **Сроки.** Добавьте поле `due: Option<u32>` — день месяца, к которому задача должна быть готова. Метод `overdue(&self, today: u32) -> Vec<Task>` возвращает просроченные невыполненные задачи.
2. **Третий отчёт.** Напишите реализацию `Report` «Метка за меткой», которая группирует задачи по меткам, и добавьте её в список отчётов одной строкой.
3. **Общий типаж для названий.** Опишите типаж `Labeled` с методом `label(self) -> &'static str`, реализуйте его для `Priority` и для `Status` и уберите лишние `match` в отчётах.
4. **Поиск по названию.** Добавьте метод `search(&self, text: &str) -> Vec<Task>`: задачи, в названии которых встречается текст без учёта регистра.
5. **Полный файл.** Сохраняйте и загружайте статус и метки, расширив формат строки. Позаботьтесь, чтобы файлы старого формата по-прежнему читались.
