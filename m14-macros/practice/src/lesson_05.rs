//! Тесты к задачам урока 14.5. Атрибутные и функциональные макросы.
//!
//! Задачи — в `derive/src/tasks.rs`. Процедурный макрос нельзя вызвать в крейте,
//! где он определён, поэтому тесты лежат здесь, в основном крейте.
//!
//! Проверка из папки `practice`: `cargo test lesson_05` — задачи 1–4.
//! Тесты задачи 5 включаются функцией `star`: до решения этой задачи они не
//! компилируются, поэтому без функции их нет в сборке:
//! `cargo test --features star lesson_05` — все задачи.
//! Эталонные решения: `cargo test --features "solutions star" lesson_05`.

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;

#[cfg(all(test, feature = "star"))]
#[path = "lesson_05_star_tests.rs"]
mod star_tests;
