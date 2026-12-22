//! Ядро «Менеджера задач»: задачи, приоритеты, хранилище и отчёты.
//!
//! Библиотека не читает аргументы и ничего не печатает на экран — этим
//! занимается программа `task-cli`. Здесь только логика, которую удобно
//! тестировать и использовать повторно.
//!
//! Наружу показаны типы и функции из корня крейта: `Manager`, `Priority`,
//! `Task`, отчёты и ошибка. Внутренние модули закрыты.

mod error;
mod manager;
mod priority;
mod report;
mod task;

pub use error::ManagerError;
pub use manager::{Manager, Stats, stats_of};
pub use priority::Priority;
pub use report::{ChecklistReport, PlainReport, Report};
pub use task::{Status, Task};
