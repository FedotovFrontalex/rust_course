//! Тесты к задачам урока 8.3.

use super::*;

fn manifest() -> String {
    let mut text = String::from("[package]\nname = \"tools\"\ndefault-run = \"convert\"\n");
    text.push_str("\n[[bin]]\nname = \"convert\"\npath = \"src/bin/convert.rs\"\n");
    text.push_str("\n[[bin]]\nname = \"check\"\npath = \"src/tools/check.rs\"\n");
    text
}

fn plain_manifest() -> String {
    String::from("[package]\nname = \"tools\"\nversion = \"0.1.0\"\n")
}

#[test]
fn crate_name_replaces_hyphens() {
    assert_eq!(crate_name("log-analyzer"), "log_analyzer");
    assert_eq!(crate_name("text_tools"), "text_tools");
}

#[test]
fn target_kind_reads_the_path() {
    assert_eq!(target_kind("src/lib.rs"), "библиотека");
    assert_eq!(target_kind("src/main.rs"), "программа");
    assert_eq!(target_kind("src/bin/count.rs"), "программа");
    assert_eq!(target_kind("tests/api.rs"), "интеграционные тесты");
    assert_eq!(target_kind("examples/demo.rs"), "пример");
    assert_eq!(target_kind("notes.txt"), "не цель");
}

#[test]
fn bin_names_follow_the_manifest() {
    assert_eq!(bin_names(&manifest()), ["convert", "check"]);
    assert_eq!(bin_names(&plain_manifest()), Vec::<String>::new());
}

#[test]
fn default_binary_is_read_from_package_section() {
    assert_eq!(default_binary(&manifest()), Some(String::from("convert")));
    assert_eq!(default_binary(&plain_manifest()), None);
}

#[test]
fn entry_points_combine_default_and_extra_binaries() {
    assert_eq!(
        entry_points(&manifest(), true),
        ["tools", "convert", "check"]
    );
    assert_eq!(entry_points(&manifest(), false), ["convert", "check"]);
}
