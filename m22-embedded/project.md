# Проект модуля 22. «Драйвер датчика и термометр»

**Модуль:** 22. Встраиваемые системы · **Проект**  
**Предыдущий урок:** [22.8. Отладка и надёжность](08-debugging-reliability.md) · **Дальше:** [Экзамен по модулю 22](exam.md)

## Постановка

Драйвер датчика температуры по I2C и термометр с гистерезисом и выводом в UART. Вся логика — на ПК под `cargo test` с заглушками шины (`embedded-hal-mock`); драйвер пишется против типажей `embedded-hal` и не знает чипа; UART — типажи крейта `embedded-io` (последовательные типажи вынесены из `embedded-hal` 1.0 в отдельный крейт).

```text
sensor-driver
|-- Cargo.toml        embedded-hal + embedded-io, мок в dev-dependencies
|-- src
|   |-- lib.rs        корень: модули и переэкспорты
|   |-- protocol.rs   пакет: XOR-сумма, разбор температуры
|   |-- driver.rs     датчик против типажа I2c (уроки 22.4 и 20.5)
|   `-- thermometer.rs гистерезис и строка UART
`-- tests
    |-- protocol_tests.rs   протокол на ПК
    |-- driver_tests.rs     драйвер с заглушкой шины
    `-- thermometer_tests.rs гистерезис и печать
```

Главная идея проекта: **логика без железа.** Протокол и гистерезис тестируются `cargo test`-ом; драйвер — дженерик по шине; UART — типаж из `embedded-io`; на плате остаётся только соединить типажами настоящие линии (уроки 22.1, 22.4 и 22.8).

## Что понадобится

- Крейты: `embedded-hal` 1.0, `embedded-io` 0.7; в `[dev-dependencies]` — `embedded-hal-mock` 0.11.
- Плата не требуется: всё тестируется на ПК.

## Как работать

Создайте крейт `cargo new sensor-driver --lib`. Этапы: протокол, драйвер, термометр, тесты.

## Этап 1. Манифест

**Файл `Cargo.toml`**

```toml
[package]
name = "sensor-driver"
version = "0.1.0"
edition = "2024"

[dependencies]
embedded-hal = "1.0"
embedded-io = "0.7"

[dev-dependencies]
embedded-hal-mock = "0.11"

[lints.clippy]
missing_errors_doc = "warn"
```

## Этап 2. Протокол датчика

**Файл `src/protocol.rs`**

```rust
//! Протокол датчика: пакет, XOR-сумма, разбор температуры.

#[derive(Debug, PartialEq)]
pub enum ParsedError {
    BadLength,
    BadChecksum,
}

/// XOR всех байтов: ноль на пакете с контрольной суммой.
pub fn checksum_xor(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, byte| acc ^ byte)
}

/// Разбор пакета: старший байт первым, сотые доли градуса.
pub fn parse_temperature(packet: &[u8]) -> Result<f64, ParsedError> {
    if packet.len() != 3 {
        return Err(ParsedError::BadLength);
    }
    if checksum_xor(packet) != 0 {
        return Err(ParsedError::BadChecksum);
    }
    let raw = u16::from_be_bytes([packet[0], packet[1]]);
    Ok(f64::from(raw) / 100.0)
}

/// Текст ошибки для журнала — как `#[error("..")]` (урок 20.6).
pub fn error_text(error: &ParsedError) -> String {
    match error {
        ParsedError::BadLength => String::from("пакет: неверная длина"),
        ParsedError::BadChecksum => String::from("пакет: контрольная сумма не сошлась"),
    }
}

#[cfg(test)]
#[path = "../tests/protocol_tests.rs"]
mod tests;
```

Пакет — три байта: старший, младший, XOR-сумма. Разбор: `u16::from_be_bytes` (уроки 22.4 и 4.5), сотые доли градуса.

## Этап 3. Драйвер против типажа

**Файл `src/driver.rs`**

```rust,ignore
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
```

Команда из даташита (`0xE1`), два шага шины — `write` и `read`; ошибки шины и протокола различаются вариантами (уроки 22.4 и 20.6).

## Этап 4. Термометр с гистерезисом

**Файл `src/thermometer.rs`**

```rust,ignore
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
```

Реле включается выше верхней границы и выключается ниже нижней — скачки температуры не дребезжат реле (конечный автомат из урока 22.5). Строка UART — `format!` с `\r\n`.

## Этап 5. Корень

**Файл `src/lib.rs`**

```rust,ignore
//! Драйвер датчика по I2C и термометр: логика без железа.
//!
//! UART — крейт `embedded-io`: последовательные типажи вынесены
//! из `embedded-hal` 1.0 в отдельный крейт (проверено по docs.rs).

pub mod driver;
pub mod protocol;
pub mod thermometer;

pub use driver::Sensor;
pub use protocol::{checksum_xor, parse_temperature, ParsedError};
pub use thermometer::Thermometer;
```


## Этап 6. Тесты

**Файл `tests/protocol_tests.rs`**

```rust,ignore
//! Тесты протокола: пакет, сумма, разбор.

use sensor_driver::{checksum_xor, error_text, parse_temperature, ParsedError};

#[test]
fn checksum_is_xor_of_bytes() {
    assert_eq!(checksum_xor(&[0x01, 0x02, 0x04]), 0x07);
    assert_eq!(checksum_xor(&[]), 0);
}

#[test]
fn packet_parses_temperature() {
    let packet = [0x0C, 0x1C, 0x10];
    assert!((parse_temperature(&packet).expect("пакет") - 31.0).abs() < 1e-9);
}

#[test]
fn bad_length_is_an_error() {
    assert_eq!(parse_temperature(&[0x0C]), Err(ParsedError::BadLength));
    assert_eq!(error_text(&ParsedError::BadLength), "пакет: неверная длина");
}

#[test]
fn bad_checksum_is_an_error() {
    let packet = [0x0C, 0x1C, 0x00];
    assert_eq!(parse_temperature(&packet), Err(ParsedError::BadChecksum));
    assert_eq!(
        error_text(&ParsedError::BadChecksum),
        "пакет: контрольная сумма не сошлась"
    );
}
```

**Файл `tests/driver_tests.rs`**

```rust,ignore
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
```

Заглушки `embedded-hal-mock` описывают транзакции: что драйвер должен отправить и что шина вернёт (уроки 22.8 и 22.4).

**Файл `tests/thermometer_tests.rs`**

```rust,ignore
//! Тесты термометра: гистерезис и строка UART.

use sensor_driver::{RelayState, Thermometer};

#[test]
fn hysteresis_switches_relay() {
    let mut thermometer = Thermometer::new(20.0, 25.0);
    assert_eq!(thermometer.update(22.0), RelayState::Off);
    assert_eq!(thermometer.update(25.0), RelayState::On);
    assert_eq!(thermometer.update(22.5), RelayState::On);
    assert_eq!(thermometer.update(20.0), RelayState::Off);
}

#[test]
fn uart_line_describes_state() {
    let mut thermometer = Thermometer::new(20.0, 25.0);
    thermometer.update(25.0);
    assert_eq!(thermometer.uart_line(25.3), "25.3 C, реле вкл\r\n");
}

#[test]
fn print_writes_bytes_to_uart() {
    use embedded_io::Write;

    struct CapturingUart {
        written: Vec<u8>,
    }

    impl CapturingUart {
        fn new() -> Self {
            CapturingUart {
                written: Vec::new(),
            }
        }
    }

    impl Write for CapturingUart {
        type Error = core::convert::Infallible;

        fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    let mut uart = CapturingUart::new();
    let mut thermometer = Thermometer::new(20.0, 25.0);
    thermometer.update(21.0);
    thermometer.print(&mut uart, 21.0).expect("запись");
    assert_eq!(
        String::from_utf8(uart.written).expect("UTF-8"),
        "21.0 C, реле выкл\r\n"
    );
}
```

Тест печати собирает байты в вектор: UART-заглушка реализует тот же типаж `Write` (уроки 22.8 и 20.1).

## Этап 7. Прогон

```console
$ cargo test
running 10 tests
...
test result: ok. 10 passed
```

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Справочная реализация

Готовый проект — в папке `project/`.

## Документация

| О чём | Где почитать |
|---|---|
| Типажи шины | [`embedded-hal::i2c::I2c`](https://docs.rs/embedded-hal/latest/embedded_hal/i2c/trait.I2c.html) |
| Последовательные типажи | [`embedded-io`](https://docs.rs/embedded-io/latest/embedded_io/) |
| Заглушки шины | [`embedded-hal-mock`](https://docs.rs/embedded-hal-mock/latest/embedded_hal_mock/) |
| Уроки модуля | [22.4 Периферия](04-hal-peripherals.md) · [22.7 Память](07-memory.md) · [22.8 Отладка](08-debugging-reliability.md) |

## Задания для самостоятельного расширения

1. **CRC вместо XOR.** Замените XOR-сумму на CRC8 по полиному из даташита.
2. **Журнал defmt.** Добавьте `defmt`-лог чтений и переходов реле (урок 22.3).
3. **Прошивка.** Перенесите термометр на плату: RTIC-задачи для чтения и печати (уроки 22.6 и 22.3).
