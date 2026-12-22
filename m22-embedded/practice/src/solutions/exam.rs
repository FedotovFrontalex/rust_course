//! Эталонные решения практических задач экзамена Модуля 22.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1. Бюджет прошивки.
pub fn budget_verdict(
    flash_kb: u32,
    ram_kb: u32,
    firmware_kb: u32,
    globals_kb: u32,
) -> &'static str {
    if firmware_kb > flash_kb {
        return "не хватает flash";
    }
    if globals_kb > ram_kb {
        return "не хватает RAM";
    }
    "помещается"
}

/// Задача 2. Адрес I2C.
pub fn i2c_address_ok(address: u8) -> bool {
    (0x08..=0x77).contains(&address)
}

/// Задача 3. Состояния вентилятора — дано.
#[derive(Debug, PartialEq)]
pub enum FanState {
    Off,
    Low,
    High,
}

/// Задача 3. События вентилятора — дано.
#[derive(Debug, PartialEq)]
pub enum FanEvent {
    Next,
    Stop,
}

/// Задача 3. Переход автомата.
pub fn step(state: &FanState, event: &FanEvent) -> FanState {
    match (state, event) {
        (FanState::Off, FanEvent::Next) => FanState::Low,
        (FanState::Low, FanEvent::Next) => FanState::High,
        (FanState::High, FanEvent::Next) => FanState::Off,
        (_, FanEvent::Stop) => FanState::Off,
    }
}

/// Задача 4. Кормление сторожа.
pub fn watchdog_ok(gaps_ms: &[u32], timeout_ms: u32) -> bool {
    gaps_ms.iter().all(|gap| *gap <= timeout_ms)
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
