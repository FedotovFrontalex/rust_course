//! Тесты к задачам урока 15.7.

use tonic::Code;

use super::*;

/// Длина, записанная в заголовке рамки.
fn declared_length(frame: &[u8]) -> u32 {
    let bytes: [u8; 4] = frame[1..5].try_into().expect("заголовок из четырёх байт");
    u32::from_be_bytes(bytes)
}

#[test]
fn encode_point_writes_small_numbers_in_one_byte_each() {
    assert_eq!(encode_point(1, 2), [0x08, 0x01, 0x10, 0x02]);
    assert_eq!(encode_point(0, 7), [0x10, 0x07]);
}

#[test]
fn encode_point_skips_default_values() {
    assert!(encode_point(0, 0).is_empty());
}

#[test]
fn encode_point_spreads_big_numbers_over_several_bytes() {
    assert_eq!(encode_point(150, 0), [0x08, 0x96, 0x01]);
    assert_eq!(encode_point(300, 0), [0x08, 0xAC, 0x02]);
}

#[test]
fn decode_point_reads_what_encode_point_wrote() {
    let bytes = encode_point(-5, 1_000_000);
    let point = decode_point(&bytes).expect("сообщение корректно");
    assert_eq!(point.x, -5);
    assert_eq!(point.y, 1_000_000);
    assert!(decode_point(&[0x08]).is_err());
}

#[test]
fn frame_adds_flag_and_length() {
    assert_eq!(frame(b"abc"), [0, 0, 0, 0, 3, b'a', b'b', b'c']);
    assert_eq!(frame(b""), [0, 0, 0, 0, 0]);
}

#[test]
fn frame_writes_the_length_in_four_bytes_big_endian() {
    assert_eq!(declared_length(&frame(&[0xFF; 300])), 300);
    assert_eq!(declared_length(&frame(&vec![0u8; 65_536])), 65_536);
}

#[test]
fn payload_returns_the_bytes_after_the_header() {
    let framed = frame(b"abc");
    let data = payload(&framed).expect("рамка корректна");
    assert_eq!(data, b"abc".as_slice());
    assert!(payload(&frame(b"")).expect("рамка корректна").is_empty());
}

#[test]
fn payload_explains_what_is_wrong() {
    assert_eq!(payload(&[0, 0, 0]), Err(FrameError::Short));
    assert_eq!(payload(&[1, 0, 0, 0, 0]), Err(FrameError::Compressed(1)));
    assert_eq!(payload(&[0, 0, 0, 0, 3, b'a']), Err(FrameError::Length(3)));
}

#[test]
fn status_for_picks_the_code_and_the_message() {
    let status = status_for(Failure::BlankTitle);
    assert_eq!(status.code(), Code::InvalidArgument);
    assert_eq!(status.message(), "название пусто");
}

#[test]
fn status_for_maps_every_failure() {
    assert_eq!(status_for(Failure::NotFound).code(), Code::NotFound);
    assert_eq!(status_for(Failure::StorageDown).code(), Code::Unavailable);
    assert_eq!(
        status_for(Failure::NotSignedIn).code(),
        Code::Unauthenticated
    );
}

#[test]
fn status_messages_are_known_in_advance() {
    assert_eq!(status_for(Failure::NotFound).message(), "задача не найдена");
    assert_eq!(
        status_for(Failure::StorageDown).message(),
        "хранилище недоступно"
    );
    assert_eq!(status_for(Failure::NotSignedIn).message(), "нужен вход");
}

#[test]
fn retryable_is_true_only_for_transient_codes() {
    assert!(retryable(Code::Unavailable));
    assert!(!retryable(Code::NotFound));
    assert!(!retryable(Code::InvalidArgument));
    assert!(!retryable(Code::Unauthenticated));
}

#[test]
fn encode_varint_uses_seven_bits_per_byte() {
    assert_eq!(encode_varint(0), [0]);
    assert_eq!(encode_varint(127), [0x7F]);
    assert_eq!(encode_varint(128), [0x80, 0x01]);
    assert_eq!(encode_varint(150), [0x96, 0x01]);
    assert_eq!(encode_varint(300), [0xAC, 0x02]);
}

#[test]
fn encode_varint_needs_at_most_ten_bytes() {
    let mut expected = vec![0x80; 9];
    expected.push(0x01);
    assert_eq!(encode_varint(1 << 63), expected);
    assert_eq!(encode_varint(u64::MAX).len(), 10);
}

#[test]
fn decode_varint_reads_what_encode_varint_wrote() {
    for value in [0, 1, 127, 128, 150, 300, 1 << 20, u64::MAX] {
        assert_eq!(decode_varint(&encode_varint(value)), Ok(value));
    }
    assert_eq!(decode_varint(&[0x96, 0x01, 0x00]), Ok(150));
}

#[test]
fn decode_varint_explains_broken_input() {
    assert_eq!(decode_varint(&[]), Err(VarintError::Empty));
    assert_eq!(decode_varint(&[0x96]), Err(VarintError::Truncated));
    assert_eq!(decode_varint(&[0x80; 10]), Err(VarintError::TooLong));
    assert_eq!(decode_varint(&[0x80; 11]), Err(VarintError::TooLong));
}

#[test]
fn wire_key_combines_the_number_and_the_type() {
    assert_eq!(wire_key(1, 0), [0x08]);
    assert_eq!(wire_key(1, 2), [0x0A]);
    assert_eq!(wire_key(2, 0), [0x10]);
    assert_eq!(wire_key(16, 2), [0x82, 0x01]);
}

#[test]
fn wire_key_matches_the_bytes_of_a_prost_message() {
    let bytes = encode_point(300, 5);
    assert_eq!(bytes[0], 0x08);
    assert_eq!(bytes[3], 0x10);
    assert_eq!(wire_key(1, 0)[0], bytes[0]);
    assert_eq!(wire_key(2, 0)[0], bytes[3]);
}

#[test]
fn read_key_splits_the_key_back() {
    assert_eq!(read_key(&[0x0A]), Ok((1, 2, 1)));
    assert_eq!(read_key(&[0x82, 0x01]), Ok((16, 2, 2)));
    assert_eq!(read_key(&[0x08, 0x01]), Ok((1, 0, 1)));
}

#[test]
fn read_key_rejects_zero_field_and_broken_varints() {
    assert_eq!(read_key(&[]), Err(VarintError::Empty));
    assert_eq!(read_key(&[0x96]), Err(VarintError::Truncated));
    assert_eq!(read_key(&[0x06]), Err(VarintError::ZeroField));
}
