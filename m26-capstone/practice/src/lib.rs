//! Каркас дипломного проекта: задачи четырёх этапов и экзамен.
//!
//! Этапные задачи четырёх уроков — в `stages.rs`, практические задачи
//! экзамена — в `exam.rs`; тесты к ним — в `stages_tests.rs` и
//! `exam_tests.rs`. Проверка из папки `practice`: `cargo test`.
//!
//! Диплом — собственный проект студента: каркас задач общий для любой темы.

pub mod exam;
pub mod stages;

#[cfg(feature = "solutions")]
pub mod solutions;
