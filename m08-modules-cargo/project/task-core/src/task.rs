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
