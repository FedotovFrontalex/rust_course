//! Учётные записи небольшого сервиса: библиотека и утилита командной строки.
//!
//! Утилита хранит записи в JSON, пароли — только в виде отпечатков Argon2, выпускает
//! токены доступа JWT и пишет события в журнал. Всё, что нужно команде, собрано в
//! [`Context`], поэтому логика проверяется тестами без терминала.
//!
//! Запуск: `cargo run -- add anna`, `cargo run -- token anna`,
//! `cargo run -- verify <токен>`.

pub mod app;
pub mod cli;
pub mod config;
pub mod error;
pub mod password;
pub mod store;
pub mod token;

pub use app::{Context, run};
pub use cli::{Cli, Command};
pub use config::Config;
pub use error::{Error, Result};
pub use store::{Account, Store};
pub use token::Claims;
