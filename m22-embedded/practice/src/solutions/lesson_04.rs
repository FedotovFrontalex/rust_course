//! Эталонные решения задач урока 22.4. «Периферия через HAL».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_04`.

/// Задача 1. Типаж по периферии.
pub fn hal_trait(kind: &str) -> &'static str {
    match kind {
        "gpio" => "digital: OutputPin и InputPin",
        "i2c" => "I2c: read, write, transaction",
        "spi" => "SpiDevice и SpiBus: быстрые линии",
        "uart" => "последовательный порт: два провода",
        "adc" => "АЦП: аналоговый в цифру",
        _ => "типаж не описан",
    }
}

/// Задача 2. Адрес I2C.
pub fn i2c_address_ok(address: u8) -> bool {
    (0x08..=0x77).contains(&address)
}

/// Задача 3. Делитель UART.
pub fn uart_divider(clock_hz: u32, baud: u32) -> u32 {
    if baud == 0 {
        return 0;
    }
    clock_hz / baud
}

/// Задача 4. Ссылка на даташит.
pub fn datasheet_ref(page: u32, section: &str) -> String {
    format!("даташит: стр. {page}, {section}")
}

/// Задача 5 со звёздочкой. XOR-сумма.
pub fn checksum_xor(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, byte| acc ^ byte)
}

#[cfg(test)]
#[path = "../lesson_04_tests.rs"]
mod tests;
