//! Задачи Модуля 14. Макросы.
//!
//! Задачи урока NN — в файле `lesson_NN.rs`, тесты к ним — в `lesson_NN_tests.rs`.
//! Проверка из папки `practice`: `cargo test lesson_NN`.
//!
//! Процедурные макросы (уроки 14.3–14.6) лежат в отдельном крейте `m14_derive` —
//! папка `derive`: процедурный макрос нельзя использовать в крейте, где он определён.
//! Поэтому в файлах этих уроков остаются только тесты.

pub mod exam;
pub mod lesson_01;
pub mod lesson_02;
pub mod lesson_03;
pub mod lesson_04;
pub mod lesson_05;
pub mod lesson_06;

#[cfg(feature = "solutions")]
pub mod solutions;
