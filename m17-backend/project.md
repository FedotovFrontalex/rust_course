# Проект модуля 17. «REST API задач»

**Модуль:** 17. Бэкенд на Rust · **Проект**  
**Предыдущий урок:** [17.8. Тестирование сервиса](08-testing.md) · **Дальше:** [Экзамен по модулю 17](exam.md)

## Постановка

Модуль 17 собрал всё, что нужно настоящему бэкенду: фреймворк `axum` (17.1), слои и ошибки (17.2), базы `sqlx` (17.3), транзакции (17.4), аутентификация (17.5), слои `tower-http` (17.6), наблюдаемость (17.7), тестирование (17.8). Проект сводит всё вместе: сервис задач с CRUD, своим типом ошибок, корректным завершением и тестами без сети.

```text
tasks-api
|-- src
|   |-- lib.rs        корень библиотеки: модули и переэкспорты
|   |-- model.rs      типы: Task, NewTask, TaskError с IntoResponse
|   |-- store.rs      типаж TaskStore и хранилище в памяти
|   |-- api.rs        маршрутизатор CRUD
|   `-- main.rs       запуск с корректным завершением
`-- tests
    `-- api.rs        интеграционные тесты через oneshot, без сети
```

Проект собирает приёмы всего модуля:

- `Router::new().route(..)` с методами `get`, `post`, `patch`, `delete` (урок 17.1);
- `State<Arc<S>>` для состояния и `IntoResponse` для ошибок (уроки 17.1–17.2);
- типаж хранилища `TaskStore` для подмены в тестах (урок 17.2);
- полный CRUD: `201`, `200`, `204`, `404`, `400` (уроки 16.1 и 17.2);
- `oneshot`-тесты без сети (уроки 17.1 и 17.8).

Главная идея проекта: **слои — это границы.** Обработчик тонкий, сервис проверяет правила, хранилище знает про данные, но ничего не знает про HTTP. Каждая граница — типаж или тип, и тест подменяет реализацию на границе.

## Что понадобится

- Крейты `axum`, `serde` (возможность `derive`), `serde_json`, `tokio` (возможности `macros`, `rt-multi-thread`, `signal`), `tower-http` (возможности `timeout`, `trace`), `http-body-util` и `bytes`.
- В `[dev-dependencies]`: `http` для сборки запросов и `tower` с возможностью `util` для `oneshot`.

Версии сверены с crates.io: `axum` 0.8.9, `tokio` 1, `serde` 1, `tower-http` 0.7.1, `tower` 0.5.3. Крейту нужен Rust 1.80 или новее — его требует `axum`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте крейт командой `cargo new tasks-api --lib` и добавляйте файлы по этапам. После каждого этапа запускайте `cargo test` (с шестого этапа) или `cargo check`.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "tasks-api"
version = "0.1.0"
edition = "2024"

[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tower-http = { version = "0.7", features = ["timeout", "trace"] }
tower = { version = "0.5", features = ["util"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread", "signal"] }
tokio-stream = "0.1"
bytes = "1"
http-body = "1"
http-body-util = "0.1"

[dev-dependencies]
http = "1"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

## Этап 2. Модель и ошибки

Типы данных и предметные ошибки: язык сервиса, не языка HTTP.

**Файл `src/model.rs`**

```rust,ignore
//! Модель данных задачи: в памяти, без базы.

use serde::{Deserialize, Serialize};

/// Задача из списка.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    /// Номер задачи.
    pub id: u32,
    /// Заголовок.
    pub title: String,
    /// Выполнена ли.
    pub done: bool,
}

/// Данные для создания задачи.
#[derive(Debug, Deserialize)]
pub struct NewTask {
    /// Заголовок.
    pub title: String,
}

/// Сбой сервиса: предметные ошибки без HTTP.
#[derive(Debug, PartialEq)]
pub enum TaskError {
    /// Задачи с таким номером нет.
    NotFound(u32),
    /// Заголовок пуст или состоит из пробелов.
    Empty,
}

impl axum::response::IntoResponse for TaskError {
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;
        let (status, text) = match self {
            Self::NotFound(id) => (StatusCode::NOT_FOUND, format!("задачи {id} нет")),
            Self::Empty => (StatusCode::BAD_REQUEST, String::from("заголовок пуст")),
        };
        (status, text).into_response()
    }
}
```

Разберите по строкам:

- `Task` — то, что уходит клиенту в JSON: поля открыты, `Serialize`/`Deserialize` от `serde` (урок 15.1);
- `NewTask` — то, что приходит на создание: без номера и статуса;
- `TaskError` — язык сервиса: `NotFound(u32)` и `Empty`; HTTP-кодов здесь нет;
- `IntoResponse` — мост в HTTP: `404` с текстом и `400` с текстом, как в уроке 17.2.

## Этап 3. Хранилище

Типаж и реализация в памяти: `CRUD` под мьютексом.

**Файл `src/store.rs`**

```rust,ignore
//! Хранилище задач в памяти и типаж для подмены в тестах.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::model::Task;
use crate::model::TaskError;

/// Граница хранилища: типаж без HTTP для подмены в тестах.
pub trait TaskStore: Send + Sync {
    /// Возвращает все задачи.
    fn list(&self) -> Vec<Task>;
    /// Возвращает задачу по номеру.
    fn get(&self, id: u32) -> Result<Task, TaskError>;
    /// Создаёт задачу и возвращает её.
    fn create(&self, title: String) -> Result<Task, TaskError>;
    /// Отмечает задачу выполненной.
    fn mark_done(&self, id: u32) -> Result<Task, TaskError>;
    /// Удаляет задачу.
    fn delete(&self, id: u32) -> Result<(), TaskError>;
}

/// Хранилище задач в памяти под мьютексом.
#[derive(Default)]
pub struct MemoryStore {
    tasks: Mutex<HashMap<u32, Task>>,
    next_id: Mutex<u32>,
}

impl TaskStore for MemoryStore {
    fn list(&self) -> Vec<Task> {
        let tasks = self.tasks.lock().expect("мьютекс свободен");
        let mut sorted: Vec<Task> = tasks.values().cloned().collect();
        sorted.sort_by_key(|task| task.id);
        sorted
    }

    fn get(&self, id: u32) -> Result<Task, TaskError> {
        let tasks = self.tasks.lock().expect("мьютекс свободен");
        tasks.get(&id).cloned().ok_or(TaskError::NotFound(id))
    }

    fn create(&self, title: String) -> Result<Task, TaskError> {
        if title.trim().is_empty() {
            return Err(TaskError::Empty);
        }
        let mut next_id = self.next_id.lock().expect("мьютекс свободен");
        *next_id += 1;
        let id = *next_id;
        drop(next_id);

        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        let task = Task {
            id,
            title,
            done: false,
        };
        tasks.insert(id, task.clone());
        Ok(task)
    }

    fn mark_done(&self, id: u32) -> Result<Task, TaskError> {
        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        let task = tasks.get_mut(&id).ok_or(TaskError::NotFound(id))?;
        task.done = true;
        Ok(task.clone())
    }

    fn delete(&self, id: u32) -> Result<(), TaskError> {
        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        tasks.remove(&id).ok_or(TaskError::NotFound(id))?;
        Ok(())
    }
}
```

Разберите по строкам:

- `TaskStore` — типаж без HTTP: пять методов, которые нужны обработчикам;
- `MemoryStore` — реализация на `HashMap` под мьютексом; счётчик номеров — свой мьютекс;
- мьютексы берутся по очереди (счётчик до словаря): порядок, создающий взаимную блокировку, невозможен;
- `create` проверяет заголовок: пустой — `TaskError::Empty`, а не паника;
- подмена на мок из урока 17.8 — реализация того же типажа.

## Этап 4. Маршрутизатор

Обработчики с состоянием: тонкий перевод вызова сервиса в ответ.

**Файл `src/api.rs`**

```rust,ignore
//! Маршрутизатор CRUD: обработчики с состоянием-хранилищем.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::model::{NewTask, Task, TaskError};
use crate::store::TaskStore;

/// Маршрутизатор CRUD над хранилищем.
pub fn build_router<S: TaskStore + 'static>(store: Arc<S>) -> Router {
    Router::new()
        .route("/tasks", get(list).post(create))
        .route(
            "/tasks/{task_id}",
            get(show).patch(mark_done).delete(remove),
        )
        .with_state(store)
}

async fn list<S: TaskStore>(
    State(store): State<Arc<S>>,
) -> Json<Vec<Task>> {
    Json(store.list())
}

async fn show<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(store.get(task_id)?))
}

async fn create<S: TaskStore>(
    State(store): State<Arc<S>>,
    Json(new): Json<NewTask>,
) -> Result<(StatusCode, Json<Task>), TaskError> {
    let task = store.create(new.title)?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn mark_done<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(store.mark_done(task_id)?))
}

async fn remove<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<StatusCode, TaskError> {
    store.delete(task_id)?;
    Ok(StatusCode::NO_CONTENT)
}
```

Разберите по строкам:

- `build_router<S: TaskStore + 'static>` — маршрутизатор для любого хранилища; состояние — `Arc<S>`;
- пять маршрутов: список, создание, просмотр, отметка, удаление;
- обработчик — `Result<Json<Task>, TaskError>`: оба варианта реализуют `IntoResponse`, поэтому `?` работает;
- `create` возвращает пару `(StatusCode::CREATED, Json(task))` — код `201` из урока 16.1;
- `remove` возвращает `204 No Content`: тело не нужно.

## Этап 5. Корень и запуск

Корень переэкспортирует главное; программа запускает сервер с корректным завершением.

**Файл `src/lib.rs`**

```rust,ignore
//! REST API задач: хранилище в памяти, CRUD через `axum`.
//!
//! Запуск: `cargo run`, затем в другом терминале:
//! `curl http://127.0.0.1:3000/tasks`,
//! `curl --data '{"title": "задача"}' http://127.0.0.1:3000/tasks`.

pub mod api;
pub mod model;
pub mod store;

pub use api::build_router;
pub use model::{NewTask, Task, TaskError};
pub use store::{MemoryStore, TaskStore};
```

**Файл `src/main.rs`**

```rust,ignore
//! Запуск сервера задач с трассировкой и корректным завершением.

use std::sync::Arc;

use tasks_api::MemoryStore;
use tokio::signal;

#[tokio::main]
async fn main() {
    let store = Arc::new(MemoryStore::default());
    let app = tasks_api::build_router(Arc::clone(&store));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("порт свободен");
    println!("слушаю 127.0.0.1:3000");
    axum::serve(listener, app)
        .with_graceful_shutdown(signal::ctrl_c())
        .await
        .expect("сервер завершился");
    println!("остановлен");
}
```

Разберите по строкам:

- `Arc::new(MemoryStore::default())` — состояние; клон на соединение дешевле данных;
- `with_graceful_shutdown(signal::ctrl_c())` — Ctrl+C дренажит текущие запросы (урок 17.7);
- программа — единственное место, которое знает про Tokio: библиотека тестируется без рантайма.

## Этап 6. Тесты

Интеграционные тесты через `oneshot`: полный CRUD без сети.

**Файл `tests/api.rs`**

```rust,ignore
//! Интеграционные тесты REST API: CRUD через `oneshot`, без сети.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use tasks_api::MemoryStore;
use tasks_api::TaskStore;

fn app() -> axum::Router {
    tasks_api::build_router(Arc::new(MemoryStore::default()))
}

async fn post_task(app: &axum::Router, title: &str) -> (StatusCode, Task) {
    let body = serde_json::to_string(&NewTask {
        title: String::from(title),
    })
    .expect("JSON собран");
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    let status = response.status();
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let task: Task = serde_json::from_slice(&body.to_bytes()).expect("JSON разобран");
    (status, task)
}

#[tokio::test]
async fn create_returns_201_and_the_task() {
    let app = app();
    let (status, task) = post_task(&app, "выучить axum").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task.title, "выучить axum");
    assert!(!task.done);
}

#[tokio::test]
async fn create_rejects_empty_title() {
    let app = app();
    let (status, task) = post_task(&app, "  ").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(task.title, "");
}

#[tokio::test]
async fn list_returns_tasks_in_order() {
    let app = app();
    let (_, first) = post_task(&app, "первая").await;
    let (_, second) = post_task(&app, "вторая").await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/tasks")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let tasks: Vec<Task> = serde_json::from_slice(&body.to_bytes()).expect("JSON разобан");
    assert_eq!(tasks, [first, second]);
}

#[tokio::test]
async fn show_returns_404_for_missing_id() {
    let app = app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/tasks/99")
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn mark_done_and_delete() {
    let app = app();
    let (_, task) = post_task(&app, "выполнить меня").await;

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::OK);
    let body = BodyExt::collect(response.into_body())
        .await
        .expect("тело собрано");
    let done_task: Task = serde_json::from_slice(&body.to_bytes()).expect("JSON разобан");
    assert!(done_task.done);

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/tasks/{}", task.id))
                .body(Body::empty())
                .expect("запрос собан"),
        )
        .await
        .expect("ответ получен");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn task_error_maps_to_status() {
    let error = TaskError::NotFound(5);
    let response = axum::response::IntoResponse::into_response(error);
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let error = TaskError::Empty;
    let response = axum::response::IntoResponse::into_response(error);
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Импорт `NewTask` для полноты.
#[allow(unused)]
fn ensure_exports() {
    let _ = std::marker::PhantomData::<NewTask>;
}
```

Разберите по строкам:

- `post_task` — помощник: собирает JSON и делает `oneshot`, возвращает статус и задачу;
- тесты проверяют коды: `201` на создание, `404` на отсутствие, `204` на удаление;
- `mark_done_and_delete` — полный цикл жизни задачи: создать, отметить, удалить, убедиться, что задача исчезла;
- `task_error_maps_to_status` — мост ошибок в статусы отдельно.

## Этап 7. Прогон

```console
$ cargo run
слушаю 127.0.0.1:3000

$ curl --data '{"title": "выучить axum"}' http://127.0.0.1:3000/tasks
{"id":1,"title":"выучить axum","done":false}
$ curl http://127.0.0.1:3000/tasks/1
{"id":1,"title":"выучить axum","done":false}
$ curl -X PATCH http://127.0.0.1:3000/tasks/1
{"id":1,"title":"выучить axum","done":true}
$ curl http://127.0.0.1:3000/tasks/99
задачи 99 нет
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo run &
$ curl http://127.0.0.1:3000/health 2>/dev/null; echo $?
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`. Проверьте руками:

- коды: создание — `201`, просмотр — `200`, удаление — `204`, отсутствие — `404`, пустой заголовок — `400`;
- порядок: список отсортирован по номерам;
- завершение: Ctrl+C дренажит текущие запросы и печатает «остановлен».

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из четырёх модулей, программа и семь интеграционных тестов. Тесты собирают запросы в памяти и вызывают службу через `oneshot` — сеть не открывается.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Крейт и маршрутизатор | [`axum`](https://docs.rs/axum/latest/axum/) · [`Router`](https://docs.rs/axum/latest/axum/routing/struct.Router.html) |
| Экстракторы и ответы | [`Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html) · [`State`](https://docs.rs/axum/latest/axum/extract/struct.State.html) · [`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html) |
| Завершение | [`axum::serve`](https://docs.rs/axum/latest/axum/serve/fn.serve.html) · [`tokio::signal::ctrl_c`](https://docs.rs/tokio/latest/tokio/signal/fn.ctrl_c.html) |
| Тесты | [`ServiceExt::oneshot`](https://docs.rs/tower/latest/tower/trait.ServiceExt.html) · [урок 10.2 «Интеграционные тесты»](../m10-testing-quality/02-integration-tests.md) |

## Задания для самостоятельного расширения

1. **База данных.** Замените `MemoryStore` на `SqlitePool` из урока 17.3: миграции, настоящие SQL-запросы, транзакции. Типаж `TaskStore` остаётся — меняется только реализация.
2. **Аутентификация.** Добавьте `POST /register` с Argon2-хешем и `POST /login` с токеном JWT из урока 17.5; защищённые маршруты — через собственный экстрактор.
3. **Фильтр и пагинация.** Добавьте параметры `?done=true` и `?limit=10&offset=0` к `GET /tasks` через экстрактор `Query`.
4. **Журнал запросов.** Добавьте слой `TraceLayer` из урока 17.6 и счётчик запросов в состоянии с эндпойнтом `/metrics`.
5. **Graceful shutdown.** Дождитесь дренажа и закройте журнал: `with_graceful_shutdown` из урока 17.7 уже стоит — допишите закрытие ресурсов после сервера.
