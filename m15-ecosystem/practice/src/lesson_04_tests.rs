//! Тесты к задачам урока 15.4. «Повседневные задачи».

use bytes::{Buf, BufMut, Bytes, BytesMut};
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;

#[test]
fn ip_addresses_finds_every_address() {
    let text = "с 10.0.0.1 на 192.168.1.254";

    assert_eq!(ip_addresses(text), ["10.0.0.1", "192.168.1.254"]);
}

#[test]
fn ip_addresses_ignores_text_without_addresses() {
    assert!(ip_addresses("версия 1.2 и 10.0").is_empty());
}

#[test]
fn ip_addresses_do_not_touch_ports() {
    let text = "адрес 127.0.0.1, порт 8080";

    assert_eq!(ip_addresses(text), ["127.0.0.1"]);
}

#[test]
fn weekday_ru_names_a_monday_and_a_sunday() {
    assert_eq!(weekday_ru("2026-12-21"), Some("понедельник"));
    assert_eq!(weekday_ru("2026-03-08"), Some("воскресенье"));
}

#[test]
fn weekday_ru_rejects_impossible_dates() {
    assert_eq!(weekday_ru("2026-02-29"), None);
    assert_eq!(weekday_ru("21.12.2026"), None);
}

#[test]
fn short_id_reads_uppercase_and_hyphenated_ids() {
    let text = "67E55044-10B1-426F-9247-BB680E5FE0C8";

    assert_eq!(short_id(text).as_deref(), Some("67e55044"));
}

#[test]
fn short_id_reads_the_simple_form() {
    let id = short_id("67e5504410b1426f9247bb680e5fe0c8");

    assert_eq!(id.as_deref(), Some("67e55044"));
}

#[test]
fn short_id_rejects_plain_text() {
    assert_eq!(short_id("привет"), None);
}

#[test]
fn lottery_with_everyone_returns_a_permutation() {
    let names = ["Анна", "Борис", "Вера"];
    let mut rng = StdRng::seed_from_u64(7);

    let mut picked = lottery(&mut rng, &names, names.len());
    picked.sort_unstable();

    assert_eq!(picked, names);
}

#[test]
fn lottery_picks_distinct_participants() {
    let names = ["Анна", "Борис", "Вера"];
    let mut rng = StdRng::seed_from_u64(11);

    let picked = lottery(&mut rng, &names, 2);

    assert_eq!(picked.len(), 2);
    assert!(picked.iter().all(|name| names.contains(name)));
    assert_ne!(picked[0], picked[1]);
}

#[test]
fn frames_round_trip_in_order() {
    let mut buffer = BytesMut::new();
    buffer.put(encode_frame("привет"));
    buffer.put(encode_frame("дальше"));
    let mut stream = buffer.freeze();

    assert_eq!(decode_frame(&mut stream).as_deref(), Some("привет"));
    assert_eq!(decode_frame(&mut stream).as_deref(), Some("дальше"));
    assert!(stream.is_empty());
}

#[test]
fn an_empty_message_is_a_valid_frame() {
    let mut frame = encode_frame("");

    assert_eq!(frame.len(), 4);
    assert_eq!(decode_frame(&mut frame).as_deref(), Some(""));
}

#[test]
fn truncated_header_is_left_alone() {
    let mut stream = Bytes::from_static(&[0, 0, 12]);

    assert_eq!(decode_frame(&mut stream), None);
    assert_eq!(stream.remaining(), 3);
}

#[test]
fn truncated_payload_is_rejected() {
    let mut stream = Bytes::from_static(&[0, 0, 0, 5, b'a']);

    assert_eq!(decode_frame(&mut stream), None);
}
