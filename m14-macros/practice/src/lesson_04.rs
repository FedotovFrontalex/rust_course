//! Тесты к задачам урока 14.4. Derive-макрос.
//!
//! Задачи — в `derive/src/tasks.rs`. Процедурный макрос нельзя вызвать в крейте,
//! где он определён, поэтому тесты лежат здесь, в основном крейте.
//!
//! Проверка из папки `practice`: `cargo test lesson_04` — задачи 1–4.
//! Тесты задачи 5 включаются функцией `star`: до решения этой задачи они не
//! компилируются, поэтому без функции их нет в сборке:
//! `cargo test --features star lesson_04` — все задачи.
//! Эталонные решения: `cargo test --features "solutions star" lesson_04`.

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;

#[cfg(all(test, feature = "star"))]
#[path = "lesson_04_star_tests.rs"]
mod star_tests;
