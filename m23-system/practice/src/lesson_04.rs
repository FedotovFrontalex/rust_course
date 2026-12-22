//! Задачи урока 23.4. «Сокеты».
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Транспорты и датаграммы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Транспорт по задаче.
#[allow(unused_variables)]
pub fn transport_choice(delivery_guarantee: bool, same_machine: bool) -> &'static str {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Тип сокета по платформе.
#[allow(unused_variables)]
pub fn local_socket_kind(os: &str) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Тайм-аут чтения.
#[allow(unused_variables)]
pub fn read_timeout_ok(timeout_ms: u32, wait_ms: u32) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Обрезка датаграммы.
#[allow(unused_variables)]
pub fn datagram_payload(payload_len: usize, buffer_cap: usize) -> usize {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Счёт пульсов.
#[allow(unused_variables)]
pub fn pulse_report(pulses: &[&str], expected_sender: &str) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
