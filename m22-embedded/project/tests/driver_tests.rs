//! Тесты драйвера: заглушки шины из embedded-hal-mock.

use embedded_hal_mock::i2c::{Mock, Transaction};
use sensor_driver::{DriverError, Sensor};

#[test]
fn driver_reads_temperature() {
    let expectations = [
        Transaction::write(0x48, vec![0xE1]),
        Transaction::read(0x48, vec![0x0C, 0x1C, 0x10]),
    ];
    let bus = Mock::new(&expectations);
    let mut sensor = Sensor::new(bus, 0x48);

    let temperature = sensor.read_temperature().expect("чтение");
    assert!((temperature - 31.0).abs() < 1e-9);
}

#[test]
fn driver_reports_checksum_failure() {
    let expectations = [
        Transaction::write(0x48, vec![0xE1]),
        Transaction::read(0x48, vec![0x0C, 0x1C, 0x00]),
    ];
    let bus = Mock::new(&expectations);
    let mut sensor = Sensor::new(bus, 0x48);

    assert_eq!(
        sensor.read_temperature(),
        Err(DriverError::Parsed(sensor_driver::ParsedError::BadChecksum))
    );
}
