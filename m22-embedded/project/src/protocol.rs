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
