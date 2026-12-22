//! Сервис задач, готовый к выпуску: конфигурация, ошибки, хранилище.

pub mod config;
pub mod errors;
pub mod store;

pub use config::{Config, ConfigError};
pub use errors::ServiceError;
pub use store::{InMemoryStore, Task, TaskStore};
