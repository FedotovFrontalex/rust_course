//! Эталонные решения задач урока 24.1. «Обзор GUI в Rust».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Задача 1. Модель UI.
pub fn ui_model(kind: &str) -> &'static str {
    match kind {
        "immediate" => "egui: интерфейс каждый кадр",
        "retained" => "iced и Slint: дерево + сообщения",
        _ => "модель не описана",
    }
}

/// Задача 2. Слои фундамента.
pub fn foundation_layer(layer: &str) -> &'static str {
    match layer {
        "window" => "winit: окно и события",
        "render" => "wgpu: рендеринг",
        _ => "слой не описан",
    }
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
pub fn counter_round(counter: &mut Counter) -> u32 {
    counter.bump();
    counter.bump();
    counter.value()
}

/// Задача 4. Выбор фреймворка.
pub fn framework_choice(criteria: &[&str]) -> &'static str {
    if criteria.contains(&"immediate") {
        "egui"
    } else if criteria.contains(&"elm") {
        "iced"
    } else if criteria.contains(&"markup") {
        "Slint или Tauri"
    } else {
        "критерий не описан"
    }
}

/// Ошибка ограничения счётчика (задача 5).
#[derive(Debug, PartialEq)]
pub enum LimitError {
    Reached { limit: u32 },
}

/// Задача 5 со звёздочкой. Ограничение счётчика.
pub fn bump_limited(counter: &mut Counter, limit: u32) -> Result<u32, LimitError> {
    if counter.value() >= limit {
        return Err(LimitError::Reached { limit });
    }
    Ok(counter.bump())
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
