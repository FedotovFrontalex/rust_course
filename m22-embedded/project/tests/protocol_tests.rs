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
