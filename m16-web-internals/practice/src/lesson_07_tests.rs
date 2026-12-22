//! Тесты к задачам урока 16.7.

use super::*;

#[test]
fn http_skips_tls() {
    assert_eq!(
        steps_for("http://example.org/a"),
        vec![Step::Dns, Step::Tcp, Step::Http]
    );
}

#[test]
fn https_adds_the_handshake() {
    assert_eq!(
        steps_for("https://example.org/a"),
        vec![Step::Dns, Step::Tcp, Step::Tls, Step::Http]
    );
    assert_eq!(steps_for("что-то без схемы"), Vec::new());
}

#[test]
fn validity_includes_the_boundaries() {
    assert!(is_valid_period(1_000, 2_000, 1_500));
    assert!(is_valid_period(1_000, 2_000, 1_000));
    assert!(is_valid_period(1_000, 2_000, 2_000));
    assert!(!is_valid_period(1_000, 2_000, 999));
    assert!(!is_valid_period(1_000, 2_000, 2_001));
}

#[test]
fn termination_choice_maps_the_combinations() {
    assert_eq!(
        termination_choice(true, true),
        "TLS завершает прокси-сервер"
    );
    assert_eq!(termination_choice(false, true), "TLS завершает приложение");
    assert_eq!(termination_choice(true, false), "TLS не нужен");
    assert_eq!(termination_choice(false, false), "TLS не нужен");
}

#[test]
fn alpn_pick_prefers_the_server_order() {
    let picked = alpn_pick(&["h2", "http/1.1"], &["http/1.1", "h2"]).expect("есть общее");
    assert_eq!(picked, "h2");
    let picked = alpn_pick(&["http/1.1"], &["h2", "http/1.1"]).expect("есть общее");
    assert_eq!(picked, "http/1.1");
}

#[test]
fn alpn_pick_reports_no_overlap() {
    assert_eq!(alpn_pick(&["h2"], &["http/1.1"]), None);
    assert_eq!(alpn_pick(&[], &["h2"]), None);
    assert_eq!(alpn_pick(&["h2"], &[]), None);
}

#[test]
fn decide_protocol_picks_the_engine() {
    assert_eq!(decide_protocol(Some("h2")), Protocol::Http2);
    assert_eq!(decide_protocol(Some("http/1.1")), Protocol::Http1);
    assert_eq!(decide_protocol(None), Protocol::Http1);
    assert_eq!(decide_protocol(Some("h3")), Protocol::Http1);
}
