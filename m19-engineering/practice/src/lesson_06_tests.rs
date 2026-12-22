//! Тесты к задачам урока 19.6. «Контейнеры и деплой».

use super::*;

#[test]
fn dockerfile_stages_counts_from_lines() {
    let lines = [
        "FROM rust:1-bookworm AS builder",
        "WORKDIR /app",
        "FROM scratch",
        "ENTRYPOINT [\"/demo\"]",
    ];
    assert_eq!(dockerfile_stages(&lines), 2);
    assert_eq!(dockerfile_stages(&["WORKDIR /app"]), 0);
}

#[test]
fn port_flag_maps_outer_to_inner() {
    assert_eq!(port_flag(8080, 80), "-p 80:8080");
}

#[test]
fn stop_sequence_names_signals() {
    assert_eq!(stop_sequence(10), "SIGTERM, ожидание 10 с, SIGKILL");
    assert_eq!(stop_sequence(3), "SIGTERM, ожидание 3 с, SIGKILL");
}

#[test]
fn is_static_checks_ldd_output() {
    assert!(is_static("not a dynamic executable"));
    assert!(!is_static("linux-vdso.so.1"));
}

#[test]
fn layer_count_sums_layer_instructions() {
    let instructions = [
        "FROM rust:1",
        "WORKDIR /app",
        "COPY . .",
        "RUN cargo build",
        "ENTRYPOINT [\"demo\"]",
    ];
    assert_eq!(layer_count(&instructions), 2);
    assert_eq!(layer_count(&[]), 0);
}
