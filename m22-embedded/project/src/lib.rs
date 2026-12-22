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
