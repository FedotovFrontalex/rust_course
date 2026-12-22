//! Эталонные решения задач урока 14.5. Атрибутные и функциональные макросы.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features "solutions star" lesson_05`.
//!
//! Сами решения лежат в крейте `m14_derive` — файл `derive/src/solutions.rs`.

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;

#[cfg(all(test, feature = "star"))]
#[path = "../lesson_05_star_tests.rs"]
mod star_tests;
