//! Практические задачи экзамена Модуля 14.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Задачи 2 и 3 — процедурные макросы. Их решайте в крейте `m14_derive`:
//! функции `derive_is_default` и `plural` в файле `practice/derive/src/tasks.rs`.
//! Эталонные решения: `cargo test --features solutions exam`.

// Задача 1. Возвращает первый аргумент вида `Some(…)` или `None`.
//
// Аргументов не меньше одного; после последнего запятая может стоять.
// Каждый аргумент вычисляется не больше одного раза, а после найденного
// остальные не вычисляются вовсе.
// Пример: `first_some!(None, Some(2), None)` даёт `Some(2)`.
#[allow(unused_macros)]
macro_rules! first_some {
    ($($args:tt)*) => {
        todo!("решите задачу 1")
    };
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
