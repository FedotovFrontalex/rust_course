# Проект модуля 3. «Модель предметной области»

**Модуль:** 3. Структуры, перечисления и сопоставление с образцом · **Проект**  
**Предыдущий урок:** [3.6. Юнит-тесты](06-unit-tests.md) · **Дальше:** [Экзамен по модулю 3](exam.md)

## Постановка

Небольшая доска задач. У каждой задачи есть название, исполнитель, приоритет и статус. Программа создаёт несколько задач, двигает их по статусам, сортирует по приоритету, печатает доску и считает, сколько задач завершено.

Проект собирает вместе всё, что вы прошли в Модуле 3:

- структура `Task`, которая владеет данными задачи;
- перечисления с данными: статус «в работе» хранит процент готовности;
- методы с `&self` и `&mut self`, конструктор `new`;
- правила изменения состояний через `match` и `matches!`;
- `#[derive(Debug, PartialEq)]` для печати и сравнения;
- срез `&[Task]` и метод срезов `swap`;
- юнит-тесты к методам.

Главная идея проекта: **описать предметную область типами так, чтобы неправильные состояния были невозможны.** Например, «начать» можно только задачу «не начата», а процент готовности никогда не превысит 100.

## Что понадобится

Уроки 3.1–3.6. Новое одно: у срезов есть метод `swap`, который меняет местами два элемента.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте проект у себя на компьютере и повторяйте каждый шаг. Готовая реализация лежит в папке `project/`: сначала пройдите проект сами, а готовый код используйте для сверки.

## Этап 1. Создание проекта

```console
$ cd C:\projects
$ cargo new task_board
$ cd task_board
```

Внешних библиотек не нужно. Коллекции вы пройдёте в Модуле 4, поэтому задачи лежат в обычном массиве.

## Этап 2. Типы предметной области

Сначала описываем, какие бывают сущности и состояния. Так компилятор узнает правила раньше, чем мы напишем хоть одно действие.

```rust,ignore
#[derive(Debug, Clone, Copy)]
enum Priority {
    Low,
    Normal,
    High,
}

#[derive(Debug, PartialEq)]
enum Status {
    Todo,
    InProgress(u8),
    Done { score: u8 },
}

#[derive(Debug)]
struct Task {
    title: String,
    assignee: String,
    priority: Priority,
    status: Status,
}
```

- `Priority` — три варианта без данных. Атрибут `Copy` разрешает передавать приоритет по значению: он занимает пару байтов.
- `Status` — три варианта, и два несут данные: процент готовности и оценку. Записать «завершена на 70%» невозможно: у варианта `Done` есть только оценка.
- `Task` владеет двумя строками и хранит приоритет со статусом.

`PartialEq` у `Status` позволит сравнивать статусы в правилах, а `Debug` — печатать задачи и писать тесты.

## Этап 3. Методы и правила

Все изменения состояния проходят через методы. Каждый метод защищает своё правило.

```rust,ignore
impl Task {
    fn new(title: String, assignee: String, priority: Priority) -> Self {
        Task {
            title,
            assignee,
            priority,
            status: Status::Todo,
        }
    }

    fn start(&mut self) {
        if self.status == Status::Todo {
            self.status = Status::InProgress(0);
        }
    }
}
```

Конструктор `new` всегда создаёт задачу «не начатой». Метод `start` срабатывает, только если задача ещё не начата: повторный вызов не сбросит готовность.

Самое сложное правило — в `advance`: прибавить готовность можно только задаче в работе, и результат не должен превысить 100:

```rust,ignore
    fn advance(&mut self, percent: u8) {
        match &mut self.status {
            Status::InProgress(current) => {
                let updated = u16::from(*current) + u16::from(percent);
                *current = if updated > 100 {
                    100
                } else {
                    updated as u8
                };
            }
            _ => {}
        }
    }
```

- `match &mut self.status` — сопоставление по изменяемой ссылке: привязка `current` тоже будет изменяемой ссылкой, и через неё можно записать новое значение.
- Сумма считается в `u16`, чтобы промежуточный результат не переполнил `u8`, а затем ограничивается сотней.
- Ветка `_ => {}` — все остальные статусы: для них метод ничего не делает.

Последние два метода:

```rust,ignore
    fn finish(&mut self, score: u8) {
        if !self.is_done() {
            self.status = Status::Done { score };
        }
    }

    fn is_done(&self) -> bool {
        matches!(self.status, Status::Done { .. })
    }
```

Завершённая задача не меняет оценку. Проверка «завершена ли» — одна строка с `matches!`.

## Этап 4. Доска: сортировка и подсчёт

```rust,ignore
fn sort_by_priority(tasks: &mut [Task]) {
    for index in 1..tasks.len() {
        let mut position = index;
        while position > 0
            && tasks[position - 1].priority.weight() < tasks[position].priority.weight()
        {
            tasks.swap(position - 1, position);
            position = position - 1;
        }
    }
}
```

Это сортировка вставками. Каждый элемент сдвигается влево, пока перед ним стоит задача с меньшим весом приоритета. Метод `weight` превращает приоритет в число: высокий — 3, обычный — 2, низкий — 1. При равных приоритетах элементы не двигаются, поэтому их порядок сохраняется.

Функции `count_done` и `print_board` принимают срез `&[Task]`: им подходит массив любой длины, и они ничего не копируют.

## Этап 5. Вспомогательные функции

Вес и название приоритета, описание статуса, подсчёт и печать выглядят так:

```rust,ignore
impl Priority {
    fn weight(self) -> u8 {
        match self {
            Priority::High => 3,
            Priority::Normal => 2,
            Priority::Low => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Priority::High => "высокий",
            Priority::Normal => "обычный",
            Priority::Low => "низкий",
        }
    }
}
```

Метод `status_label` у `Task` заменяет статус текстом:

```rust,ignore
    fn status_label(&self) -> String {
        match &self.status {
            Status::Todo => String::from("не начата"),
            Status::InProgress(percent) => format!("в работе, {}%", percent),
            Status::Done { score } => format!("готово, оценка {}", score),
        }
    }
```

Сопоставление идёт по ссылке `&self.status`: метод только читает данные варианта, и ничто никуда не перемещается.

```rust,ignore
fn count_done(tasks: &[Task]) -> usize {
    let mut count = 0;
    for task in tasks {
        if task.is_done() {
            count = count + 1;
        }
    }
    count
}

fn print_board(tasks: &[Task]) {
    let mut number = 1;
    for task in tasks {
        println!(
            "{}. [{}] {} — {}, {}",
            number,
            task.priority.label(),
            task.title,
            task.assignee,
            task.status_label()
        );
        number = number + 1;
    }
}
```

## Этап 6. Программа целиком

```rust,ignore
fn main() {
    let mut tasks = [
        Task::new(
            String::from("Настроить сборку"),
            String::from("Анна"),
            Priority::High,
        ),
        Task::new(
            String::from("Написать README"),
            String::from("Борис"),
            Priority::Low,
        ),
        Task::new(
            String::from("Проверить тесты"),
            String::from("Вера"),
            Priority::Normal,
        ),
        Task::new(
            String::from("Исправить опечатки"),
            String::from("Анна"),
            Priority::Normal,
        ),
    ];

    tasks[0].start();
    tasks[0].advance(60);
    tasks[1].finish(4);
    tasks[2].start();
    tasks[2].advance(100);
    tasks[2].finish(5);
    tasks[3].start();
    tasks[3].advance(30);

    sort_by_priority(&mut tasks);
    println!("--- Доска задач ---");
    print_board(&tasks);
    println!();
    println!("Завершено задач: {} из {}", count_done(&tasks), tasks.len());
}
```

```text
--- Доска задач ---
1. [высокий] Настроить сборку — Анна, в работе, 60%
2. [обычный] Проверить тесты — Вера, готово, оценка 5
3. [обычный] Исправить опечатки — Анна, в работе, 30%
4. [низкий] Написать README — Борис, готово, оценка 4

Завершено задач: 2 из 4
```

Задачи с обычным приоритетом стоят в исходном порядке: сортировка устойчива. Заметьте: задаче «Написать README» оценка поставлена без начала работы — метод `finish` не требует статуса «в работе». Если это неправильно для вашей предметной области, правило легко ужесточить (задание 4).

## Финальная проверка

Перед тем как считать проект законченным, выполните в папке проекта:

```console
$ cargo fmt
$ cargo clippy
$ cargo test
$ cargo run
```

Проект засчитан, если доска печатается, сортировка верна, правила состояний подтверждены тестами, замечаний нет.

## Справочная реализация

Готовый проект — в папке `project/`. К методам написаны пять тестов: начало только у не начатой задачи, предел готовности, неизменность оценки после завершения, порядок сортировки и подсчёт завершённых. Прочитайте их: это пример того, как тесты описывают правила предметной области.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Структуры и методы | [Книга, гл. 5.0](https://doc.rust-lang.org/book/ch05-00-structs.html) ([перевод](https://doc.rust-lang.ru/book/ch05-00-structs.html)) · [Книга, гл. 5.3](https://doc.rust-lang.org/book/ch05-03-method-syntax.html) ([перевод](https://doc.rust-lang.ru/book/ch05-03-method-syntax.html)) |
| Перечисления и `match` | [Книга, гл. 6.0](https://doc.rust-lang.org/book/ch06-00-enums.html) ([перевод](https://doc.rust-lang.ru/book/ch06-00-enums.html)) · [Книга, гл. 6.2](https://doc.rust-lang.org/book/ch06-02-match.html) ([перевод](https://doc.rust-lang.ru/book/ch06-02-match.html)) |
| `matches!` и образцы | [std: `matches!`](https://doc.rust-lang.org/std/macro.matches.html) · [Справочник: образцы](https://doc.rust-lang.org/reference/patterns.html) |
| Срезы: передача по ссылке и обмен элементов | [std: срезы](https://doc.rust-lang.org/std/primitive.slice.html) · [`swap`](https://doc.rust-lang.org/std/primitive.slice.html#method.swap) |
| Юнит-тесты | [Книга, гл. 11.1](https://doc.rust-lang.org/book/ch11-01-writing-tests.html) ([перевод](https://doc.rust-lang.ru/book/ch11-01-writing-tests.html)) · [Справочник: атрибуты тестирования](https://doc.rust-lang.org/reference/attributes/testing.html) |

## Задания для самостоятельного расширения

1. **Отменённая задача.** Добавьте вариант `Cancelled(String)` с причиной отмены. Методы `start`, `advance` и `finish` не должны менять отменённую задачу, а `status_label` — печатать причину.
2. **Задачи исполнителя.** Напишите функцию, которая печатает только задачи данного исполнителя: `fn print_for(tasks: &[Task], assignee: &str)`.
3. **Просроченные задачи.** Добавьте поле `due_week: u8` — срок в неделях. Метод `is_overdue(&self, current_week: u8)` возвращает `true`, если задача не завершена и срок прошёл. Печать доски помечает такие задачи знаком `(!)`.
4. **Методы возвращают результат.** Пусть `start` и `finish` возвращают `true`, если состояние изменилось, и `false`, если правило запретило. Напишите тест на оба исхода.
5. **Средняя готовность.** Верните средний процент по задачам в работе: `Option<f64>` — `None`, если таких задач нет.
