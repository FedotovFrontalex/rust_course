//! Задачи Модуля 16. Веб изнутри: от TCP до собственного фреймворка.
//!
//! Задачи урока NN — в файле `lesson_NN.rs`, тесты к ним — в `lesson_NN_tests.rs`.
//! Проверка из папки `practice`: `cargo test lesson_NN`.
//!
//! Зависимости добавляются по мере написания уроков: каждая строка в `Cargo.toml`
//! соответствует уроку, в котором крейт впервые нужен.

pub mod exam;
pub mod lesson_01;
pub mod lesson_02;
pub mod lesson_03;
pub mod lesson_04;
pub mod lesson_05;
pub mod lesson_06;
pub mod lesson_07;
pub mod lesson_08;

#[cfg(feature = "solutions")]
pub mod solutions;
