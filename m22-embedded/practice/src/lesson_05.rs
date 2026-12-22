//! Задачи урока 22.5. «Прерывания и таймеры».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Дедлайны и автоматы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Реальное время.
#[allow(unused_variables)]
pub fn can_complete(deadline_us: u32, work_us: u32) -> bool {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Длина критической секции.
#[allow(unused_variables)]
pub fn section_ok(inside_us: u32, worst_isr_us: u32) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Приоритеты прерываний.
#[allow(unused_variables)]
pub fn priority_order(priorities: &[u8]) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Состояния вентилятора — дано.
#[derive(Debug, PartialEq)]
pub enum FanState {
    Off,
    Low,
    High,
}

/// Задача 4. События вентилятора — дано.
#[derive(Debug, PartialEq)]
pub enum FanEvent {
    Next,
    Stop,
}

/// Задача 4. Переход автомата.
#[allow(unused_variables)]
pub fn step(state: &FanState, event: &FanEvent) -> FanState {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Тики таймера.
#[allow(unused_variables)]
pub fn timer_ticks(budget_ms: u32, tick_ms: u32) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
