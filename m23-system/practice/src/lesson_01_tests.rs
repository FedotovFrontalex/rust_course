//! Тесты к задачам урока 23.1. «Взаимодействие с ОС».

use super::*;

#[test]
fn layer_description_names_layers() {
    assert_eq!(layer_description("std"), "std::os: безопасно, по умолчанию");
    assert_eq!(
        layer_description("libc"),
        "libc: небезопасные FFI-объявления"
    );
    assert_eq!(layer_description("nix"), "nix: безопасная POSIX-специфика");
    assert_eq!(
        layer_description("rustix"),
        "rustix: безопасная POSIX-специфика"
    );
    assert_eq!(layer_description("tokio"), "слой не описан");
}

#[test]
fn available_without_os_splits_core_and_std() {
    assert!(available_without_os("Option"));
    assert!(available_without_os("Result"));
    assert!(available_without_os("slice"));
    assert!(!available_without_os("std::fs"));
    assert!(!available_without_os("std::net"));
    assert!(!available_without_os("threads"));
    assert!(!available_without_os("HashMap"));
}

#[test]
fn descriptor_kind_maps_platforms() {
    assert_eq!(descriptor_kind("linux"), "fd: число");
    assert_eq!(descriptor_kind("macos"), "fd: число");
    assert_eq!(descriptor_kind("windows"), "HANDLE: указатель-подобный");
    assert_eq!(descriptor_kind("wasm"), "платформа не описана");
}

#[test]
fn process_launch_maps_platforms() {
    assert_eq!(process_launch("linux"), "fork + exec");
    assert_eq!(process_launch("macos"), "fork + exec");
    assert_eq!(process_launch("windows"), "CreateProcess");
    assert_eq!(process_launch("wasm"), "платформа не описана");
}

#[test]
fn write_call_count_rounds_up() {
    assert_eq!(write_call_count(4096, 1024), 4);
    assert_eq!(write_call_count(4097, 1024), 5);
    assert_eq!(write_call_count(100, 0), 0);
}
