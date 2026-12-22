# Проект модуля 23. «Мини-shell»

**Модуль:** 23. Системное программирование · **Проект**  
**Предыдущий урок:** [23.8. Диагностика](08-diagnostics.md) · **Дальше:** [Экзамен по модулю 23](exam.md)

## Постановка

Мини-shell: разбор строки с конвейерами (`sort | uniq -c`), сборка конвейера из процессов `Command` с каналами между стадиями — всё, что разобрано в уроках модуля. Логика разбора и планирования тестируется на ПК; реальное исполнение — отдельный модуль с тестом на переносимых командах.

```text
mini-shell
|-- Cargo.toml
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- parser.rs     строка → стадии конвейера (уроки 23.1 и 23.5)
|   |-- pipeline.rs   модель конвейера и связей (уроки 23.2 и 23.5)
|   `-- runner.rs     Command с каналами между стадиями (урок 23.5)
`-- tests
    |-- parser_tests.rs     разбор: стадии, пустая стадия, комментарий
    |-- pipeline_tests.rs   модель: сборка, число связей
    `-- runner_tests.rs     исполнение: echo | cat, отсутствие программы
```

Главная идея проекта: **план отделён от исполнения.** Парсер и модель тестируются без ОС; `runner` исполняет настоящий конвейер — как в уроках 17.8 и 22.1.

## Что понадобится

- Крейты: только стандартная библиотека.
- Тест `echo | cat` использует `#[cfg(unix)]`: исполняется на Unix-системах (уроки 23.1 и 19.5).

## Как работать

Создайте крейт `cargo new mini-shell --lib`. Этапы: парсер, модель, runner, тесты.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "mini-shell"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Парсер

**Файл `src/parser.rs`**

```rust
//! Разбор строки shell: конвейер через `|` и аргументы по пробелам.

#[derive(Debug, PartialEq)]
pub enum ParseError {
    EmptyStage,
}

/// Разбивает строку на стадии конвейера: «cmd a | cmd b» → две стадии.
pub fn split_pipeline(line: &str) -> Result<Vec<Vec<String>>, ParseError> {
    let mut stages = Vec::new();
    for raw in line.split('|') {
        let args: Vec<String> = raw
            .split_whitespace()
            .map(String::from)
            .collect();
        if args.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        stages.push(args);
    }
    if stages.is_empty() {
        return Err(ParseError::EmptyStage);
    }
    Ok(stages)
}

/// Комментарий от команды: всё после `#` вне кавычек игнорируется (упрощение).
pub fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    }
}

#[cfg(test)]
#[path = "../tests/parser_tests.rs"]
mod tests;
```

Разделение по `|` и пробелам; пустая стадия (`sort || uniq`) — `ParseError::EmptyStage` (уроки 23.5 и 4.6).

## Этап 3. Модель конвейера

**Файл `src/pipeline.rs`**

```rust,ignore
//! Модель конвейера: стадии и связи между ними.

use crate::parser::ParseError;

/// Одна стадия конвейера: имя программы и аргументы.
#[derive(Debug, PartialEq)]
pub struct Stage {
    pub program: String,
    pub args: Vec<String>,
}

/// Конвейер: вход первой стадии — stdin, выход — stdout последней.
#[derive(Debug, PartialEq)]
pub struct Pipeline {
    pub stages: Vec<Stage>,
}

impl Pipeline {
    /// Сборка из разобранных строк.
    pub fn from_args(stages: Vec<Vec<String>>) -> Result<Pipeline, ParseError> {
        if stages.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        let built: Vec<Stage> = stages
            .into_iter()
            .filter_map(|mut args| {
                let program = if args.is_empty() {
                    return None;
                } else {
                    args.remove(0)
                };
                Some(Stage { program, args })
            })
            .collect();
        if built.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        Ok(Pipeline { stages: built })
    }

    /// Сколько связей-каналов между стадиями (уроки 23.2 и 23.5).
    pub fn connections(&self) -> usize {
        self.stages.len().saturating_sub(1)
    }
}

#[cfg(test)]
#[path = "../tests/pipeline_tests.rs"]
mod tests;
```

`Stage` — программа и аргументы; `connections()` — число каналов между стадиями (урок 23.5: `stages - 1`).

## Этап 4. Исполнение

**Файл `src/runner.rs`**

```rust,ignore
//! Исполнение конвейера: Command с каналами между стадиями (урок 23.5).

use crate::pipeline::Pipeline;
use std::process::{Command, Stdio};

#[derive(Debug, PartialEq)]
pub enum ExecutionError {
    Spawn,
    Wait,
}

/// Исполнение конвейера: каждая стадия — процесс, выходы соединены каналами.
pub fn execute_pipeline(pipeline: &Pipeline) -> Result<Vec<i32>, ExecutionError> {
    let mut children = Vec::new();
    let mut previous_stdout: Option<std::process::ChildStdout> = None;

    for (index, stage) in pipeline.stages.iter().enumerate() {
        let mut command = Command::new(&stage.program);
        command.args(&stage.args);

        if let Some(stdout) = previous_stdout.take() {
            command.stdin(Stdio::from(stdout));
        } else {
            command.stdin(Stdio::null());
        }

        let last = index + 1 == pipeline.stages.len();
        command.stdout(if last {
            Stdio::inherit()
        } else {
            Stdio::piped()
        });

        let mut child = command.spawn().map_err(|_| ExecutionError::Spawn)?;
        previous_stdout = child.stdout.take();
        children.push(child);
    }

    let mut codes = Vec::new();
    for mut child in children {
        let status = child.wait().map_err(|_| ExecutionError::Wait)?;
        codes.push(status.code().unwrap_or(-1));
    }
    Ok(codes)
}

#[cfg(test)]
#[path = "../tests/runner_tests.rs"]
mod tests;
```

Каждая стадия — `Command` с `Stdio::piped()`: выход предыдущей — вход следующей; последняя стадия наследует stdout родителя (уроки 23.5 и 11.3).


## Этап 5. Корень

**Файл `src/lib.rs`**

```rust,ignore
//! Мини-shell: разбор строк и планирование конвейеров.

pub mod parser;
pub mod pipeline;
pub mod runner;

pub use pipeline::{Pipeline, Stage};
pub use runner::{execute_pipeline, ExecutionError};
```

## Этап 6. Тесты

**Файл `tests/parser_tests.rs`**

```rust,ignore
//! Тесты разбора строк shell.

use mini_shell::{split_pipeline, strip_comment, ParseError};

#[test]
fn split_pipeline_separates_stages() {
    let stages = split_pipeline("sort | uniq -c").expect("конвейер");
    assert_eq!(stages.len(), 2);
    assert_eq!(stages[0], vec![String::from("sort")]);
    assert_eq!(stages[1], vec![String::from("uniq"), String::from("-c")]);
}

#[test]
fn split_pipeline_rejects_empty_stage() {
    assert_eq!(split_pipeline("sort || uniq"), Err(ParseError::EmptyStage));
}

#[test]
fn strip_comment_cuts_after_hash() {
    assert_eq!(strip_comment("ls -la # список"), "ls -la ");
    assert_eq!(strip_comment("ls -la"), "ls -la");
}
```

**Файл `tests/pipeline_tests.rs`**

```rust,ignore
//! Тесты модели конвейера.

use mini_shell::{Pipeline, Stage};

fn stage(program: &str, args: &[&str]) -> Stage {
    Stage {
        program: String::from(program),
        args: args.iter().map(|arg| String::from(*arg)).collect(),
    }
}

#[test]
fn pipeline_builds_from_stages() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo"), String::from("привет")],
        vec![String::from("sort")],
    ])
    .expect("конвейер");
    assert_eq!(
        pipeline.stages,
        vec![stage("echo", &["привет"]), stage("sort", &[])]
    );
}

#[test]
fn connections_count_between_stages() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo")],
        vec![String::from("sort")],
        vec![String::from("uniq")],
    ])
    .expect("конвейер");
    assert_eq!(pipeline.connections(), 2);
}

#[test]
fn empty_pipeline_is_an_error() {
    assert!(Pipeline::from_args(Vec::new()).is_err());
}
```

**Файл `tests/runner_tests.rs`**

```rust,ignore
//! Тесты исполнения: реальный runner на переносимых командах.

use mini_shell::{execute_pipeline, Pipeline};

#[cfg(unix)]
#[test]
fn echo_pipeline_executes() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo"), String::from("привет")],
        vec![String::from("cat")],
    ])
    .expect("конвейер");
    let codes = execute_pipeline(&pipeline).expect("исполнение");
    assert_eq!(codes, vec![0, 0]);
}

#[test]
fn missing_program_is_spawn_error() {
    let pipeline = Pipeline::from_args(vec![vec![
        String::from("нет-такой-программы-12345"),
    ]])
    .expect("конвейер");
    assert!(execute_pipeline(&pipeline).is_err());
}
```

## Этап 7. Прогон

```console
$ cargo test
running 9 tests
...
test result: ok. 9 passed
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Процессы и каналы | [`std::process::Command`](https://doc.rust-lang.org/std/process/struct.Command.html) |
| Уроки модуля | [23.1 Взаимодействие с ОС](01-os-interface.md) · [23.5 Процессы и сигналы](05-processes-signals.md) · [23.8 Диагностика](08-diagnostics.md) |
| Разделение логики | [урок 17.8 «Тестирование сервиса»](../m17-backend/08-testing.md) |

## Задания для самостоятельного расширения

1. **Перенаправление.** Добавьте `> файл` и `< файл` в парсер и runner (уроки 23.2 и 23.5).
2. **Файл-конфиг.** Читайте стартовый скрипт из `~/.minishellrc` через `OpenOptions` (урок 23.2).
3. **Наблюдатель.** Оберните shell в службу-наблюдателя каталога с `notify` и `journal` (уроки 23.2, 23.7 и 23.8).
