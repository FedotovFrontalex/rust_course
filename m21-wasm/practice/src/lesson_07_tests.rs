//! Тесты к задачам урока 21.7. «Отладка, тестирование, размер».

use super::*;

#[test]
fn panic_hook_effect_describes_modes() {
    assert_eq!(
        panic_hook_effect("with"),
        "паника: сообщение и стек в console.error"
    );
    assert_eq!(panic_hook_effect("auto"), "режим не описан");
}

#[test]
fn test_runner_names_commands() {
    assert_eq!(
        test_runner("headless"),
        "wasm-pack test --headless --chrome"
    );
    assert_eq!(test_runner("node"), "wasm-pack test --node");
    assert_eq!(test_runner("plain"), "cargo test");
    assert_eq!(test_runner("wasmtime"), "неизвестный раннер");
}

#[test]
fn size_verdict_compares_limit() {
    assert_eq!(size_verdict(250, 300), "в лимите: 250 КБ");
    assert_eq!(size_verdict(400, 300), "превышение: 100 КБ");
}

#[test]
fn size_report_sorts_desc() {
    let items = [("parse", 19), ("fmt", 42)];
    assert_eq!(
        size_report(&items),
        vec![String::from("fmt: 42 КБ"), String::from("parse: 19 КБ")]
    );
    assert!(size_report(&[]).is_empty());
}

#[test]
fn mapped_frames_counts_sources() {
    let frames = ["demo.rs:42", "demo_bg.wasm:0x1234", "lib.rs:7"];
    assert_eq!(mapped_frames(&frames), 2);
    let raw = ["demo_bg.wasm:0x1234"];
    assert_eq!(mapped_frames(&raw), 0);
}
