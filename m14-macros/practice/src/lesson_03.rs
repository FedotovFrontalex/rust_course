//! Тесты к задачам урока 14.3. Процедурные макросы.
//!
//! Процедурный макрос нельзя вызвать в крейте, где он определён, поэтому
//! тесты лежат здесь, в основном крейте, а задачи — в `derive/src/tasks.rs`.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//! Проверка эталонных решений: `cargo test --features solutions lesson_03`.

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
