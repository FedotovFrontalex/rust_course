//! Эталонные решения задач урока 16.8. «Производительность и устойчивость».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Задача 1. Значение на позиции `p`-го процента.
pub fn percentile(sorted: &[u64], p: usize) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let index = p * sorted.len() / 100;
    sorted.get(index).copied()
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
pub fn take(bucket: &mut TokenBucket) -> bool {
    let elapsed = bucket.last.elapsed().as_secs_f64();
    bucket.last = std::time::Instant::now();
    let refill = elapsed * f64::from(bucket.fill_rate);
    bucket.tokens = (bucket.tokens + refill).min(f64::from(bucket.capacity));
    if bucket.tokens >= 1.0 {
        bucket.tokens -= 1.0;
        true
    } else {
        false
    }
}

/// Задача 3. Очередь с пределом: лишнее — из головы.
pub fn push_bounded(queue: &mut std::collections::VecDeque<String>, item: String, cap: usize) {
    if cap == 0 {
        return;
    }
    while queue.len() >= cap {
        queue.pop_front();
    }
    queue.push_back(item);
}

/// Задача 4. План кусков не больше `chunk_max`.
pub fn chunk_plan(total: usize, chunk_max: usize) -> Vec<usize> {
    if chunk_max == 0 {
        return Vec::new();
    }
    let mut plan = Vec::new();
    let mut remaining = total;
    while remaining > 0 {
        let chunk = remaining.min(chunk_max);
        plan.push(chunk);
        remaining -= chunk;
    }
    plan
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
pub fn decide_under_load(
    active: usize,
    active_limit: usize,
    queued: usize,
    queue_limit: usize,
) -> OverloadDecision {
    if active < active_limit {
        return OverloadDecision::Accept;
    }
    if queued < queue_limit {
        return OverloadDecision::Queue;
    }
    OverloadDecision::Reject
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
