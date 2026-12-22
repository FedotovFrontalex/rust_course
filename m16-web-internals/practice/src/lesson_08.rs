//! Задачи урока 16.8. «Производительность и устойчивость».
//!
//! Проверка из папки `practice`: `cargo test lesson_08`.
//!
//! Перцентили, токен-ведро, очередь с пределом, план кусков и политика
//! перегрузки — без сети. Задача 5 — со звёздочкой.

/// Задача 1. Значение на позиции `p`-го процента.
#[allow(unused_variables)]
pub fn percentile(sorted: &[u64], p: usize) -> Option<u64> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Токен-ведро (задача 2).
#[derive(Debug)]
pub struct TokenBucket {
    /// Предел ведра.
    pub capacity: u32,
    /// Наполнение: токенов в секунду.
    pub fill_rate: u32,
    /// Накопленные токены, включая доли.
    pub tokens: f64,
    /// Момент последнего обращения.
    pub last: std::time::Instant,
}

impl TokenBucket {
    /// Создаёт полное ведро.
    pub fn new(capacity: u32, fill_rate: u32) -> Self {
        TokenBucket {
            capacity,
            fill_rate,
            tokens: f64::from(capacity),
            last: std::time::Instant::now(),
        }
    }
}

/// Задача 2. Тратит токен, сначала пополнив ведро по времени.
#[allow(unused_variables)]
pub fn take(bucket: &mut TokenBucket) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Очередь с пределом: лишнее — из головы.
#[allow(unused_variables)]
pub fn push_bounded(queue: &mut std::collections::VecDeque<String>, item: String, cap: usize) {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. План кусков не больше `chunk_max`.
#[allow(unused_variables)]
pub fn chunk_plan(total: usize, chunk_max: usize) -> Vec<usize> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Решение при перегрузке (задача 5).
#[derive(Debug, PartialEq)]
pub enum OverloadDecision {
    /// Места среди активных есть.
    Accept,
    /// Активных на пределе, очередь не полна.
    Queue,
    /// Очередь полна: отказ с кодом 503.
    Reject,
}

/// Задача 5 со звёздочкой. Политика перегрузки.
#[allow(unused_variables)]
pub fn decide_under_load(
    active: usize,
    active_limit: usize,
    queued: usize,
    queue_limit: usize,
) -> OverloadDecision {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_08_tests.rs"]
mod tests;
