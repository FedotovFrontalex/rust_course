//! Тесты к задачам урока 19.5. «Кроссплатформенность».

use super::*;

#[test]
fn os_family_sorts_platforms() {
    assert_eq!(os_family("linux"), "unix");
    assert_eq!(os_family("macos"), "unix");
    assert_eq!(os_family("windows"), "windows");
    assert_eq!(os_family("beos"), "неизвестное семейство");
}

#[test]
fn triple_summary_explains_parts() {
    assert_eq!(
        triple_summary("x86_64-unknown-linux-gnu"),
        "архитектура x86_64, ОС linux, среда gnu"
    );
    assert_eq!(
        triple_summary("aarch64-apple-darwin"),
        "архитектура aarch64, ОС darwin, среда нет"
    );
}

#[test]
fn rustup_command_names_target() {
    assert_eq!(
        rustup_command("x86_64-unknown-linux-musl"),
        "rustup target add x86_64-unknown-linux-musl"
    );
}

#[test]
fn needs_cross_compares_host_and_target() {
    assert!(needs_cross("x86_64-pc-windows-msvc", "aarch64-apple-darwin"));
    assert!(!needs_cross("x86_64-pc-windows-msvc", "x86_64-pc-windows-msvc"));
}

#[test]
fn platform_report_sorts_native_and_cross() {
    let host = "x86_64-pc-windows-msvc";
    let targets = ["x86_64-pc-windows-msvc", "aarch64-apple-darwin"];
    assert_eq!(
        platform_report(host, &targets),
        vec![
            String::from("родная сборка x86_64-pc-windows-msvc"),
            String::from("кросс-сборка aarch64-apple-darwin"),
        ]
    );
}
