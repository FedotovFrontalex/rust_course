//! Задачи урока 14.6. Качество макросов.
//!
//! Задачи 1–3 — в крейте `m14_derive`: файлы `derive/src/tasks.rs` (функции
//! `type_name_method`, `default_field_names`, `check_struct`) и `derive/src/tests.rs`.
//! Их проверяют из папки `derive`: `cargo test`.
//!
//! Задача 4 — в этом файле. Проверка из папки `practice`: `cargo test lesson_06`.
//!
//! Задача 5 со звёздочкой — проверка сообщений об ошибках через trybuild:
//! файл `tests/lesson_06_ui.rs`.

/// Задача 4. Ограничивает значение диапазоном.
#[allow(unused_variables)]
pub fn clamp<T: Ord>(value: T, low: T, high: T) -> T {
    // TODO: решите задачу 4 — напишите функцию вместо макроса
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
