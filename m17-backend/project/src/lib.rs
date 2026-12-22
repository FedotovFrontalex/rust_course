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
