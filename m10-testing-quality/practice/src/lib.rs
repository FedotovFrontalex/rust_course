//! Задачи Модуля 10. Тестирование и качество.
//!
//! Крейт-библиотека: задачи лежат в модулях `lesson_NN`, тесты к ним — в
//! `src/lesson_NN_tests.rs`. Задачи урока 10.2 проверяются интеграционными
//! тестами из папки `tests/`.

pub mod exam;
pub mod lesson_01;
pub mod lesson_02;
pub mod lesson_03;
pub mod lesson_04;
pub mod lesson_05;
pub mod lesson_06;
pub mod lesson_07;

#[cfg(feature = "solutions")]
pub mod solutions;
