//! Тесты к задачам урока 22.4. «Периферия через HAL».

use super::*;

#[test]
fn hal_trait_names_peripherals() {
    assert_eq!(hal_trait("gpio"), "digital: OutputPin и InputPin");
    assert_eq!(hal_trait("i2c"), "I2c: read, write, transaction");
    assert_eq!(hal_trait("spi"), "SpiDevice и SpiBus: быстрые линии");
    assert_eq!(hal_trait("uart"), "последовательный порт: два провода");
    assert_eq!(hal_trait("adc"), "АЦП: аналоговый в цифру");
    assert_eq!(hal_trait("can"), "типаж не описан");
}

#[test]
fn i2c_address_ok_gates_reserved() {
    assert!(i2c_address_ok(0x48));
    assert!(i2c_address_ok(0x08));
    assert!(i2c_address_ok(0x77));
    assert!(!i2c_address_ok(0x00));
    assert!(!i2c_address_ok(0x78));
}

#[test]
fn uart_divider_computes_ratio() {
    assert_eq!(uart_divider(16_000_000, 115_200), 138);
    assert_eq!(uart_divider(16_000_000, 0), 0);
}

#[test]
fn datasheet_ref_cites_page() {
    assert_eq!(
        datasheet_ref(42, "I2C timing"),
        "даташит: стр. 42, I2C timing"
    );
}

#[test]
fn checksum_xor_folds_bytes() {
    assert_eq!(checksum_xor(&[0x01, 0x02, 0x04]), 0x07);
    assert_eq!(checksum_xor(&[]), 0);
    assert_eq!(checksum_xor(&[0xFF, 0xFF]), 0);
}
