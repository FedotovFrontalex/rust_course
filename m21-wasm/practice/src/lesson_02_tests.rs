//! Тесты к задачам урока 21.2. «Инструменты и первая сборка».

use super::*;

#[test]
fn pkg_files_names_four_files() {
    assert_eq!(
        pkg_files("demo"),
        vec![
            String::from("demo_bg.wasm"),
            String::from("demo.js"),
            String::from("demo_bg.wasm.d.ts"),
            String::from("package.json"),
        ]
    );
}

#[test]
fn esm_import_builds_statement() {
    let exports = ["add", "mul"];
    assert_eq!(
        esm_import("demo", &exports),
        "import init, { add, mul } from './demo.js';"
    );
    assert_eq!(esm_import("demo", &[]), "import init from './demo.js';");
}

#[test]
fn build_command_names_targets() {
    assert_eq!(build_command("web"), "wasm-pack build --target web");
    assert_eq!(build_command("bundler"), "wasm-pack build --target bundler");
    assert_eq!(build_command("nodejs"), "wasm-pack build --target nodejs");
    assert_eq!(build_command("jvm"), "неизвестная цель");
}

#[test]
fn grow_memory_never_shrinks() {
    assert_eq!(grow_memory(65_537, 1), 2);
    assert_eq!(grow_memory(100, 1), 1);
    assert_eq!(grow_memory(200_000, 4), 4);
}

#[test]
fn gz_size_multiplies_and_rounds() {
    assert_eq!(gz_size(200, 50, 0.4), 100);
    assert_eq!(gz_size(100, 100, 0.25), 50);
}
