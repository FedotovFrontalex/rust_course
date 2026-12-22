//! Практические задачи экзамена Модуля 22.
//!
//! Проверка из папки `practice`: `cargo test exam`.
//!
//! Бюджеты, адреса и автоматы — без сети и зависимостей.
//! Эталонные решения: `cargo test --features solutions exam`.

/// Задача 1. Бюджет прошивки.
#[allow(unused_variables)]
pub fn budget_verdict(flash_kb: u32, ram_kb: u32, firmware_kb: u32, globals_kb: u32) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Адрес I2C.
#[allow(unused_variables)]
pub fn i2c_address_ok(address: u8) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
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
#[allow(unused_variables)]
pub fn step(state: &FanState, event: &FanEvent) -> FanState {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Кормление сторожа.
#[allow(unused_variables)]
pub fn watchdog_ok(gaps_ms: &[u32], timeout_ms: u32) -> bool {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
