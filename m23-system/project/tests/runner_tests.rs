//! Тесты исполнения: реальный runner на переносимых командах.

use mini_shell::{execute_pipeline, Pipeline};

#[cfg(unix)]
#[test]
fn echo_pipeline_executes() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo"), String::from("привет")],
        vec![String::from("cat")],
    ])
    .expect("конвейер");
    let codes = execute_pipeline(&pipeline).expect("исполнение");
    assert_eq!(codes, vec![0, 0]);
}

#[test]
fn missing_program_is_spawn_error() {
    let pipeline = Pipeline::from_args(vec![vec![
        String::from("нет-такой-программы-12345"),
    ]])
    .expect("конвейер");
    assert!(execute_pipeline(&pipeline).is_err());
}
