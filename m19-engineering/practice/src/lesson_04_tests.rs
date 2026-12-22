//! Тесты к задачам урока 19.4. «CI/CD».

use super::*;

#[test]
fn stage_for_maps_steps() {
    assert_eq!(stage_for("fmt"), "стиль");
    assert_eq!(stage_for("clippy"), "линтеры");
    assert_eq!(stage_for("test"), "тесты");
    assert_eq!(stage_for("build"), "сборка");
    assert_eq!(stage_for("bench"), "неизвестный шаг");
}

#[test]
fn matrix_job_count_multiplies() {
    let oses = ["ubuntu-latest", "windows-latest", "macos-latest"];
    let toolchains = ["stable", "nightly"];
    assert_eq!(matrix_job_count(&oses, &toolchains), 6);
    assert_eq!(matrix_job_count(&[], &toolchains), 0);
}

#[test]
fn release_asset_name_joins_parts() {
    assert_eq!(
        release_asset_name("parser-opt", "1.2.0", "x86_64-pc-windows-msvc"),
        "parser-opt-1.2.0-x86_64-pc-windows-msvc.zip"
    );
}

#[test]
fn pipeline_ok_blocks_on_core_steps() {
    assert!(!pipeline_ok(&["test"]));
    assert!(!pipeline_ok(&["fmt", "doc"]));
    assert!(pipeline_ok(&["doc"]));
    assert!(pipeline_ok(&[]));
}

#[test]
fn pipeline_failures_lists_missing_steps() {
    let required = ["fmt", "clippy", "test", "build"];
    let passed = ["fmt", "test"];
    assert_eq!(
        pipeline_failures(&required, &passed),
        vec![String::from("clippy"), String::from("build")]
    );
    let all = ["fmt", "test"];
    assert!(pipeline_failures(&all, &all).is_empty());
}
