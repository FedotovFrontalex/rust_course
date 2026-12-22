//! Задачи урока 1.8. Стиль кода.
//!
//! Функции в файле уже работают, но написаны небрежно.
//! Проверка из папки `practice`: `cargo test lesson_08`.

// Задача 1. Уберите лишнее: функцию ждёт предупреждение компилятора
// и замечание Clippy.
pub fn hours(minutes: u32) -> u32 {
    let mut result = minutes / 60;
    return result;
}

// Задача 2. Бесполезная переменная.
pub fn average(first: i32, second: i32) -> i32 {
    let unused = 0;
    (first + second) / 2
}

// Задача 3. Форматирование: расставьте отступы командой cargo fmt.
pub fn half(n: f64) -> f64 {
n / 2.0
    }

// Задача 4. Добавьте каждой функции документирующий комментарий.

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
