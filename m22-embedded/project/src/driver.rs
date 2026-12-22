//! Драйвер датчика против типажа `I2c` — чип неизвестен (уроки 22.4 и 20.5).

use crate::protocol::{parse_temperature, ParsedError};
use embedded_hal::i2c::I2c;

/// Регистр команды чтения температуры — из даташита.
pub const REGISTER_TEMPERATURE: u8 = 0xE1;

#[derive(Debug, PartialEq)]
pub enum DriverError {
    Bus,
    Parsed(ParsedError),
}

/// Драйвер датчика: дженерик по шине.
pub struct Sensor<I2C> {
    bus: I2C,
    address: u8,
}

impl<I2C> Sensor<I2C>
where
    I2C: I2c,
{
    /// Датчик на шине с адресом из даташита.
    pub fn new(bus: I2C, address: u8) -> Self {
        Sensor { bus, address }
    }

    /// Чтение температуры: команда, три байта, разбор протокола.
    pub fn read_temperature(&mut self) -> Result<f64, DriverError> {
        self.bus
            .write(self.address, &[REGISTER_TEMPERATURE])
            .map_err(|_| DriverError::Bus)?;
        let mut packet = [0u8; 3];
        self.bus
            .read(self.address, &mut packet)
            .map_err(|_| DriverError::Bus)?;
        parse_temperature(&packet).map_err(DriverError::Parsed)
    }
}

#[cfg(test)]
#[path = "../tests/driver_tests.rs"]
mod tests;
