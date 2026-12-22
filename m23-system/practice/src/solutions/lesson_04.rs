//! Эталонные решения задач урока 23.4. «Сокеты».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Транспорт по задаче.
pub fn transport_choice(delivery_guarantee: bool, same_machine: bool) -> &'static str {
    match (delivery_guarantee, same_machine) {
        (true, _) => "TCP",
        (false, true) => "Unix-сокет",
        (false, false) => "UDP",
    }
}

/// Задача 2. Тип сокета по платформе.
pub fn local_socket_kind(os: &str) -> &'static str {
    match os {
        "linux" | "macos" => "Unix-сокет: файл-порт",
        "windows" => "именованный канал",
        _ => "платформа не описана",
    }
}

/// Задача 3. Тайм-аут чтения.
pub fn read_timeout_ok(timeout_ms: u32, wait_ms: u32) -> bool {
    wait_ms <= timeout_ms
}

/// Задача 4. Обрезка датаграммы.
pub fn datagram_payload(payload_len: usize, buffer_cap: usize) -> usize {
    payload_len.min(buffer_cap)
}

/// Задача 5 со звёздочкой. Счёт пульсов.
pub fn pulse_report(pulses: &[&str], expected_sender: &str) -> usize {
    pulses
        .iter()
        .filter(|pulse| {
            pulse
                .split_once('/')
                .map(|(sender, _)| sender == expected_sender)
                .unwrap_or(false)
        })
        .count()
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
