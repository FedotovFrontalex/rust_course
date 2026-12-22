//! Эталонные решения практических задач экзамена Модуля 14.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.
//!
//! Задачи 2 и 3 — процедурные макросы; их решения лежат в крейте `m14_derive`
//! в файле `derive/src/solutions.rs`.

// Задача 1. Возвращает первый аргумент вида `Some(…)` или `None`.
//
// Базовая ветвь — один аргумент; во второй первый аргумент проверяется
// выражением `match`, поэтому он вычисляется ровно один раз, а остаток
// уходит рекурсивному вызову.
#[allow(unused_macros)]
macro_rules! first_some {
    ($only:expr $(,)?) => {
        $only
    };
    ($first:expr $(, $rest:expr)+ $(,)?) => {
        match $first {
            found @ Some(_) => found,
            _ => first_some!($($rest),+),
        }
    };
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
