//! Тесты к задачам урока 13.5: раскладка типов.

use std::mem::size_of;

use super::*;

#[test]
fn header_offsets_follow_the_c_layout() {
    assert_eq!(header_offsets(), [0, 4, 8]);
}

#[test]
fn header_size_is_padded_to_the_alignment() {
    assert_eq!(header_size(), 12);
}

#[test]
fn point_fields_follow_the_declaration_order() {
    assert_eq!(point_offsets(), [0, 4, 8]);
}

#[test]
fn port_has_no_overhead_inside_option() {
    assert_eq!(port_sizes(), [2, 2]);
}

#[test]
fn niche_saves_four_bytes_per_element() {
    assert_eq!(saved_bytes(1), 4);
    assert_eq!(saved_bytes(1_000_000), 4_000_000);
}

#[test]
fn no_savings_for_an_empty_collection() {
    assert_eq!(saved_bytes(0), 0);
}

#[test]
fn parse_header_reads_fields_at_the_c_offsets() {
    let mut bytes = [0u8; size_of::<Header>()];
    bytes[0] = 3;
    bytes[4..8].copy_from_slice(&258u32.to_ne_bytes());
    bytes[8..10].copy_from_slice(&255u16.to_ne_bytes());

    let header = parse_header(&bytes).expect("заголовок прочитан");

    assert_eq!(header, Header { version: 3, length: 258, flags: 255 });
}

#[test]
fn parse_header_rejects_a_short_buffer() {
    assert_eq!(parse_header(&[0u8; 11]), None);
}
