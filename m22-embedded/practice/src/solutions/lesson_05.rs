//! Эталонные решения задач урока 22.5. «Прерывания и таймеры».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Реальное время.
pub fn can_complete(deadline_us: u32, work_us: u32) -> bool {
    work_us <= deadline_us
}

/// Задача 2. Длина критической секции.
pub fn section_ok(inside_us: u32, worst_isr_us: u32) -> &'static str {
    if inside_us > worst_isr_us {
        "длинно: обработчик опоздает"
    } else {
        "допустимо"
    }
}

/// Задача 3. Приоритеты прерываний.
pub fn priority_order(priorities: &[u8]) -> bool {
    priorities.windows(2).all(|pair| pair[0] < pair[1])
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
pub fn step(state: &FanState, event: &FanEvent) -> FanState {
    match (state, event) {
        (FanState::Off, FanEvent::Next) => FanState::Low,
        (FanState::Low, FanEvent::Next) => FanState::High,
        (FanState::High, FanEvent::Next) => FanState::Off,
        (_, FanEvent::Stop) => FanState::Off,
    }
}

/// Задача 5 со звёздочкой. Тики таймера.
pub fn timer_ticks(budget_ms: u32, tick_ms: u32) -> u32 {
    if tick_ms == 0 {
        return 0;
    }
    budget_ms.div_ceil(tick_ms)
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
