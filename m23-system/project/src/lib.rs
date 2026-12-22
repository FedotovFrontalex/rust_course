//! Мини-shell: разбор строк и планирование конвейеров.

pub mod parser;
pub mod pipeline;
pub mod runner;

pub use pipeline::{Pipeline, Stage};
pub use runner::{execute_pipeline, ExecutionError};
