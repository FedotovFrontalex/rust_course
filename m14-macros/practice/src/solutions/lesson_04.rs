//! Эталонные решения задач урока 14.4. Derive-макрос.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features "solutions star" lesson_04`.
//!
//! Сами решения лежат в крейте `m14_derive` — файл `derive/src/solutions.rs`.

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;

#[cfg(all(test, feature = "star"))]
#[path = "../lesson_04_star_tests.rs"]
mod star_tests;
