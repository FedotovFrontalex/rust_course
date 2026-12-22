//! Задачи урока 24.1. «Обзор GUI в Rust».
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.
//!
//! Модели UI и логика счётчика — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Модель UI.
#[allow(unused_variables)]
pub fn ui_model(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Слои фундамента.
#[allow(unused_variables)]
pub fn foundation_layer(layer: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Логика счётчика — дано.
#[derive(Debug, PartialEq, Default)]
pub struct Counter {
    value: u32,
}

impl Counter {
    /// Новый счётчик.
    pub fn new() -> Self {
        Counter { value: 0 }
    }

    /// Нажатие: увеличение значения.
    pub fn bump(&mut self) -> u32 {
        self.value += 1;
        self.value
    }

    /// Сброс.
    pub fn reset(&mut self) {
        self.value = 0;
    }

    /// Текущее значение.
    pub fn value(&self) -> u32 {
        self.value
    }
}

/// Задача 3. Раунд из двух нажатий.
#[allow(unused_variables)]
pub fn counter_round(counter: &mut Counter) -> u32 {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Выбор фреймворка.
#[allow(unused_variables)]
pub fn framework_choice(criteria: &[&str]) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Ошибка ограничения счётчика (задача 5).
#[derive(Debug, PartialEq)]
pub enum LimitError {
    Reached { limit: u32 },
}

/// Задача 5 со звёздочкой. Ограничение счётчика.
#[allow(unused_variables)]
pub fn bump_limited(counter: &mut Counter, limit: u32) -> Result<u32, LimitError> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
