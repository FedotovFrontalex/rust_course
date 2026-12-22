//! Задачи урока 11.5. Атомарные типы.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::time::Duration;

/// Задача 1. Счётчик попаданий без блокировки.
#[derive(Default)]
pub struct Hits {
    #[allow(dead_code)]
    count: AtomicUsize,
}

impl Hits {
    /// Создаёт счётчик с нулём.
    pub fn new() -> Self {
        // TODO: решите задачу 1
        todo!()
    }

    /// Увеличивает значение на `amount`.
    #[allow(unused_variables)]
    pub fn add(&self, amount: usize) {
        // TODO: решите задачу 1
        todo!()
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> usize {
        // TODO: решите задачу 1
        todo!()
    }
}

/// Задача 2. Счётчик, который не растёт выше предела.
pub struct Limited {
    #[allow(dead_code)]
    value: AtomicUsize,
    #[allow(dead_code)]
    cap: usize,
}

impl Limited {
    /// Создаёт счётчик с нулевым значением и пределом `cap`.
    #[allow(unused_variables)]
    pub fn new(cap: usize) -> Self {
        // TODO: решите задачу 2
        todo!()
    }

    /// Прибавляет единицу не выше предела и возвращает новое значение.
    pub fn increase(&self) -> usize {
        // TODO: решите задачу 2
        todo!()
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> usize {
        // TODO: решите задачу 2
        todo!()
    }
}

/// Задача 3. Защёлка: `trip` возвращает `true` только первому.
#[derive(Default)]
pub struct Latch {
    #[allow(dead_code)]
    taken: AtomicBool,
}

impl Latch {
    /// Создаёт незащёлкнутую защёлку.
    pub fn new() -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// Возвращает `true` первому вызвавшему, остальным — `false`.
    pub fn trip(&self) -> bool {
        // TODO: решите задачу 3
        todo!()
    }
}

/// Задача 4. Спит `tick` и считает шаги, пока флаг не поднимется.
#[allow(unused_variables)]
pub fn run_until_stopped(stop: &AtomicBool, tick: Duration) -> usize {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 4. Спит `after` и поднимает флаг.
#[allow(unused_variables)]
pub fn stop_after(stop: &AtomicBool, after: Duration) {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Ресурс на несколько одновременных пользователей.
pub struct Slots {
    #[allow(dead_code)]
    free: AtomicUsize,
}

impl Slots {
    /// Создаёт ресурс на `capacity` пользователей.
    #[allow(unused_variables)]
    pub fn new(capacity: usize) -> Self {
        // TODO: решите задачу 5
        todo!()
    }

    /// Занимает слот; `false`, если свободных нет.
    pub fn acquire(&self) -> bool {
        // TODO: решите задачу 5
        todo!()
    }

    /// Возвращает слот.
    pub fn release(&self) {
        // TODO: решите задачу 5
        todo!()
    }

    /// Число свободных слотов.
    pub fn available(&self) -> usize {
        // TODO: решите задачу 5
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
