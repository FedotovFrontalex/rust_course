//! Задачи урока 22.4. «Периферия через HAL».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Адреса, делители и суммы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Типаж по периферии.
#[allow(unused_variables)]
pub fn hal_trait(kind: &str) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Адрес I2C.
#[allow(unused_variables)]
pub fn i2c_address_ok(address: u8) -> bool {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Делитель UART.
#[allow(unused_variables)]
pub fn uart_divider(clock_hz: u32, baud: u32) -> u32 {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Ссылка на даташит.
#[allow(unused_variables)]
pub fn datasheet_ref(page: u32, section: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. XOR-сумма.
#[allow(unused_variables)]
pub fn checksum_xor(bytes: &[u8]) -> u8 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
