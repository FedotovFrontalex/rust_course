//! Практические задачи экзамена по Модулю 11.
//!
//! Проверка из папки `practice`: `cargo test exam`.

use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

/// Задача 1. Прогресс: сколько из `total` шагов выполнено.
pub struct Progress {
    #[allow(dead_code)]
    done: AtomicUsize,
    #[allow(dead_code)]
    total: usize,
}

impl Progress {
    /// Создаёт прогресс на `total` шагов; ничего не выполнено.
    #[allow(unused_variables)]
    pub fn new(total: usize) -> Self {
        // TODO: решите задачу 1
        todo!()
    }

    /// Отмечает один выполненный шаг — не выше `total`.
    pub fn advance(&self) {
        // TODO: решите задачу 1
        todo!()
    }

    /// Доля выполненного в процентах, округлённая вниз; при нуле шагов — `0`.
    pub fn percent(&self) -> u32 {
        // TODO: решите задачу 1
        todo!()
    }
}

/// Задача 2. Каждый текст проходит через канал с пределом и возвращается
/// в верхнем регистре — в порядке входа.
#[allow(unused_variables)]
pub fn echo_bounded(texts: Vec<String>, capacity: usize) -> Vec<String> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Кэш: значение вычисляется один раз и хранится по ключу.
#[derive(Default)]
pub struct Cache {
    #[allow(dead_code)]
    entries: Mutex<Vec<(String, String)>>,
}

impl Cache {
    /// Создаёт пустой кэш.
    pub fn new() -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// `true`, если сохранённых значений нет.
    pub fn is_empty(&self) -> bool {
        // TODO: решите задачу 3
        todo!()
    }

    /// Возвращает значение по ключу; отсутствующее вычисляет через `make`
    /// и сохраняет — один раз, даже при одновременных вызовах.
    #[allow(unused_variables)]
    pub fn get_or_insert_with(&self, key: &str, make: impl FnOnce() -> String) -> String {
        // TODO: решите задачу 3
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
