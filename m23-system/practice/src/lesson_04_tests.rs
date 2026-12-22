//! Тесты к задачам урока 23.4. «Сокеты».

use super::*;

#[test]
fn transport_choice_covers_matrix() {
    assert_eq!(transport_choice(true, false), "TCP");
    assert_eq!(transport_choice(false, true), "Unix-сокет");
    assert_eq!(transport_choice(false, false), "UDP");
    assert_eq!(transport_choice(true, true), "TCP");
}

#[test]
fn local_socket_kind_maps_platforms() {
    assert_eq!(local_socket_kind("linux"), "Unix-сокет: файл-порт");
    assert_eq!(local_socket_kind("macos"), "Unix-сокет: файл-порт");
    assert_eq!(local_socket_kind("windows"), "именованный канал");
    assert_eq!(local_socket_kind("wasm"), "платформа не описана");
}

#[test]
fn read_timeout_ok_uses_deadline() {
    assert!(read_timeout_ok(500, 100));
    assert!(read_timeout_ok(500, 500));
    assert!(!read_timeout_ok(500, 800));
}

#[test]
fn datagram_payload_takes_min() {
    assert_eq!(datagram_payload(300, 256), 256);
    assert_eq!(datagram_payload(100, 256), 100);
    assert_eq!(datagram_payload(100, 0), 0);
}

#[test]
fn pulse_report_filters_by_sender() {
    let pulses = ["127.0.0.1:5/ок", "10.0.0.2:5/ок", "127.0.0.1:5/ок"];
    assert_eq!(pulse_report(&pulses, "127.0.0.1:5"), 2);
    assert_eq!(pulse_report(&[], "127.0.0.1:5"), 0);
}
