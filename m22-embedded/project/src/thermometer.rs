//! Термометр: гистерезис и строка для UART — чистая логика.

use crate::driver::Sensor;
use embedded_io::Write;

/// Состояние термометра: включено ли реле.
#[derive(Debug, PartialEq)]
pub enum RelayState {
    Off,
    On,
}

/// Термометр с гистерезисом: границы включения и выключения.
pub struct Thermometer {
    low_c: f64,
    high_c: f64,
    relay: RelayState,
}

impl Thermometer {
    /// Термометр с гистерезисом: реле включается выше `high_c`,
    /// выключается ниже `low_c`.
    pub fn new(low_c: f64, high_c: f64) -> Self {
        Thermometer {
            low_c,
            high_c,
            relay: RelayState::Off,
        }
    }

    /// Текущее состояние реле.
    pub fn relay(&self) -> RelayState {
        self.relay.clone()
    }

    /// Обновление по температуре: гистерезис — скачки не дребезжат реле.
    pub fn update(&mut self, temperature_c: f64) -> RelayState {
        if temperature_c >= self.high_c {
            self.relay = RelayState::On;
        } else if temperature_c <= self.low_c {
            self.relay = RelayState::Off;
        }
        self.relay.clone()
    }

    /// Строка для UART: температура и состояние реле.
    pub fn uart_line(&self, temperature_c: f64) -> String {
        let relay = match self.relay {
            RelayState::On => "вкл",
            RelayState::Off => "выкл",
        };
        format!("{temperature_c:.1} C, реле {relay}\r\n")
    }

    /// Печать через типаж `Write` крейта `embedded-io`.
    pub fn print<U: Write>(&self, uart: &mut U, temperature_c: f64) -> Result<(), U::Error> {
        let line = self.uart_line(temperature_c);
        uart.write(line.as_bytes())
    }
}

/// Чтение и печать одной строки цикла: датчик + термометр.
pub fn read_and_print<I2C, U>(
    sensor: &mut Sensor<I2C>,
    thermometer: &mut Thermometer,
    uart: &mut U,
) -> Result<(), U::Error>
where
    I2C: embedded_hal::i2c::I2c,
    U: Write,
{
    let temperature = sensor.read_temperature().unwrap_or(f64::NAN);
    thermometer.update(temperature);
    thermometer.print(uart, temperature)
}

#[cfg(test)]
#[path = "../tests/thermometer_tests.rs"]
mod tests;
