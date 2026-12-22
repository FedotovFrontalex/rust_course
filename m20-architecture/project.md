# Проект модуля 20. «Выпуск сервиса»

**Модуль:** 20. Архитектура и паттерны · **Проект**  
**Предыдущий урок:** [20.7. Решения и компромиссы](07-decisions.md) · **Дальше:** [Экзамен по модулю 20](exam.md)

## Постановка

Сервис задач из Модуля 17 доводится до выпуска: границы — типаж хранилища у потребителя, ошибки — типизированный enum с HTTP-статусами, конфигурация — из окружения, вокруг — `ci.yml` и Dockerfile. Проект собирает решения модуля в крейт `tasks-release`, готовый к релизному пайплайну из Модуля 19.

```text
tasks-release
|-- Cargo.toml
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- config.rs     конфигурация из окружения
|   |-- errors.rs     типизированные ошибки и HTTP-статусы (урок 20.6)
|   `-- store.rs      типаж хранилища и память (уроки 17.2 и 20.5)
|-- tests
|   `-- service.rs    интеграционные тесты
|-- Dockerfile        многоэтапная сборка (урок 19.6)
`-- .github
    `-- workflows
        `-- ci.yml    пайплайн (урок 19.4)
```

Главная идея проекта: **выпуск — это границы.** Типаж объявляет сервис, а не хранилище; ошибки — контракт со статусами; конфигурация — окружение, а не константы; сборка и проверка — чужими руками (CI и Docker), по одним и тем же правилам на любой машине.

## Что понадобится

- Крейты: только стандартная библиотека.
- Файлы инфраструктуры: `Dockerfile` и `ci.yml` — текст проекта, без запуска.

## Как работать

Создайте крейт `cargo new tasks-release --lib`. Этапы идут от домена наружу: хранилище, ошибки, конфигурация, запуск, инфраструктура.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "tasks-release"
version = "0.1.0"
edition = "2024"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Хранилище за типажом

**Файл `src/store.rs`**

```rust,ignore
//! Хранилище задач: типаж у потребителя, реализация в памяти (уроки 17.2 и 20.5).

use crate::errors::ServiceError;

#[derive(Debug, PartialEq)]
pub struct Task {
    pub id: u64,
    pub title: String,
}

/// Граница хранения: домен ничего не знает о реализациях.
pub trait TaskStore {
    fn create(&mut self, title: &str) -> Result<Task, ServiceError>;
    fn list(&self) -> Vec<&Task>;
    fn delete(&mut self, id: u64) -> Result<(), ServiceError>;
}

/// Хранилище в памяти — как в проекте Модуля 17.
pub struct InMemoryStore {
    next_id: u64,
    tasks: Vec<Task>,
}

impl InMemoryStore {
    pub fn new() -> Self {
        InMemoryStore {
            next_id: 1,
            tasks: Vec::new(),
        }
    }
}

impl Default for InMemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskStore for InMemoryStore {
    fn create(&mut self, title: &str) -> Result<Task, ServiceError> {
        if title.trim().is_empty() {
            return Err(ServiceError::BadRequest {
                reason: String::from("текст пуст"),
            });
        }
        let task = Task {
            id: self.next_id,
            title: String::from(title),
        };
        self.next_id += 1;
        self.tasks.push(task.clone());
        Ok(task)
    }

    fn list(&self) -> Vec<&Task> {
        self.tasks.iter().collect()
    }

    fn delete(&mut self, id: u64) -> Result<(), ServiceError> {
        let length = self.tasks.len();
        self.tasks.retain(|task| task.id != id);
        if self.tasks.len() == length {
            return Err(ServiceError::NotFound { id });
        }
        Ok(())
    }
}
```

Типаж `TaskStore` объявляет сервис: `create`, `list`, `delete`. Реализация в памяти — одна из возможных; SQLite-адаптер подключился бы без правки сервиса (урок 20.5).


## Этап 3. Ошибки и статусы

**Файл `src/errors.rs`**

```rust
//! Типизированные ошибки и их HTTP-статусы (уроки 20.6 и 17.2).

#[derive(Debug, PartialEq)]
pub enum ServiceError {
    NotFound { id: u64 },
    BadRequest { reason: String },
    Internal,
}

impl ServiceError {
    /// Текст для пользователя — то, что дал бы `#[error("..")]`.
    pub fn display(&self) -> String {
        match self {
            ServiceError::NotFound { id } => format!("задача {id} не найдена"),
            ServiceError::BadRequest { reason } => format!("плохой запрос: {reason}"),
            ServiceError::Internal => String::from("внутренняя ошибка"),
        }
    }

    /// HTTP-статус — мост `IntoResponse` из урока 17.2.
    pub fn http_status(&self) -> u16 {
        match self {
            ServiceError::NotFound { .. } => 404,
            ServiceError::BadRequest { .. } => 400,
            ServiceError::Internal => 500,
        }
    }
}
```

Каждый вариант ошибки знает свой HTTP-статус и текст — мост `IntoResponse` из урока 17.2 сводится к этим двум методам.

## Этап 4. Конфигурация

**Файл `src/config.rs`**

```rust
//! Конфигурация из окружения: хост и порт с умолчаниями.

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    BadPort { value: String },
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    /// Конфигурация из пар «ключ-значение» — как переменные окружения.
    pub fn from_pairs(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let mut host = String::from("127.0.0.1");
        let mut port = 8080;
        for (key, value) in pairs {
            match *key {
                "HOST" => host = String::from(*value),
                "PORT" => {
                    let parsed = value
                        .parse::<u16>()
                        .map_err(|_| ConfigError::BadPort {
                            value: String::from(*value),
                        })?;
                    port = parsed;
                }
                _ => {}
            }
        }
        Ok(Config { host, port })
    }

    /// Адрес для привязки слушателя.
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
```

Порт разбирается в `u16` с ошибкой `BadPort`, а не `unwrap`-ом: чек-лист ревью из урока 19.7.

## Этап 5. Корень и запуск

**Файл `src/lib.rs`**

```rust,ignore
//! Сервис задач, готовый к выпуску: конфигурация, ошибки, хранилище.

pub mod config;
pub mod errors;
pub mod store;

pub use config::{Config, ConfigError};
pub use errors::ServiceError;
pub use store::{InMemoryStore, Task, TaskStore};
```

**Файл `src/main.rs`**

```rust
//! Запуск сервиса: конфигурация из окружения и план остановки.

fn main() {
    let host = std::env::var("HOST").unwrap_or_else(|_| String::from("127.0.0.1"));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8080);

    println!("слушаем {host}:{port}");
    println!("остановка: SIGTERM -> дренаж соединений (уроки 17.7 и 19.6)");
}
```

```console
$ cargo run --quiet
слушаем 127.0.0.1:8080
остановка: SIGTERM -> дренаж соединений (уроки 17.7 и 19.6)
$ HOST=0.0.0.0 PORT=9000 cargo run --quiet
слушаем 0.0.0.0:9000
```

## Этап 6. Тесты

**Файл `tests/service.rs`**

```rust,ignore
//! Интеграционные тесты сервиса.

use tasks_release::{Config, InMemoryStore, ServiceError, TaskStore};

#[test]
fn config_reads_env_with_defaults() {
    let config = Config::from_pairs(&[]).expect("конфигурация");
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 8080);
    assert_eq!(config.address(), "127.0.0.1:8080");
}

#[test]
fn config_reads_host_and_port() {
    let config = Config::from_pairs(&[("HOST", "0.0.0.0"), ("PORT", "9000")]).expect("конфигурация");
    assert_eq!(config.address(), "0.0.0.0:9000");
}

#[test]
fn config_rejects_bad_port() {
    assert_eq!(
        Config::from_pairs(&[("PORT", "восемьдесят")]),
        Err(tasks_release::ConfigError::BadPort {
            value: String::from("восемьдесят"),
        })
    );
}

#[test]
fn store_creates_and_lists() {
    let mut store = InMemoryStore::new();
    let first = store.create("первая").expect("создание");
    assert_eq!(first.id, 1);
    let _ = store.create("вторая").expect("создание");
    assert_eq!(store.list().len(), 2);
}

#[test]
fn store_rejects_empty_title() {
    let mut store = InMemoryStore::new();
    assert_eq!(
        store.create("   "),
        Err(ServiceError::BadRequest {
            reason: String::from("текст пуст"),
        })
    );
}

#[test]
fn store_deletes_or_reports_not_found() {
    let mut store = InMemoryStore::new();
    let task = store.create("задача").expect("создание");
    assert_eq!(store.delete(task.id), Ok(()));
    assert_eq!(store.delete(99), Err(ServiceError::NotFound { id: 99 }));
}

#[test]
fn errors_map_to_http_statuses() {
    assert_eq!(ServiceError::NotFound { id: 1 }.http_status(), 404);
    assert_eq!(
        ServiceError::BadRequest {
            reason: String::from("текст пуст"),
        }
        .http_status(),
        400
    );
    assert_eq!(ServiceError::Internal.http_status(), 500);
    assert_eq!(
        ServiceError::NotFound { id: 3 }.display(),
        "задача 3 не найдена"
    );
}
```

## Этап 7. Инфраструктура выпуска

**Файл `Dockerfile`**

```dockerfile
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/tasks-release /usr/local/bin/tasks-release
ENTRYPOINT ["tasks-release"]
```

**Файл `.github/workflows/ci.yml`**

```yaml
name: ci

on:
  push:
    branches: [main]
  pull_request:

jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test --all-features
```

Матрица ОС из урока 19.4 проверяет сервис на всех платформах; Dockerfile из урока 19.6 упакует релиз — `docker build -t tasks-release .`

## Этап 8. Прогон

```console
$ cargo test
$ cargo run --quiet
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ docker build -t tasks-release .
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Сервис-исходник | [проект Модуля 17](../m17-backend/project.md) |
| Ошибки и статусы | [урок 20.6 «Ошибки приложения»](06-app-errors.md) |
| Инфраструктура | [урок 19.4 «CI/CD»](../m19-engineering/04-cicd.md) · [урок 19.6 «Контейнеры»](../m19-engineering/06-containers-deploy.md) |

## Задания для самостоятельного расширения

1. **Адаптер SQLite.** Реализуйте `TaskStore` на sqlx из урока 17.3 — без правки сервиса.
2. **Слой для заголовков.** Добавьте слой-функцию из урока 17.6 с заголовком `x-release`.
3. **Мускульный релиз.** Соберите статический бинарник musl из урока 19.5 и пересоберите Dockerfile на `FROM scratch`.
