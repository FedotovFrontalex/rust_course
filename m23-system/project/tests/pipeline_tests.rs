//! Тесты модели конвейера.

use mini_shell::{Pipeline, Stage};

fn stage(program: &str, args: &[&str]) -> Stage {
    Stage {
        program: String::from(program),
        args: args.iter().map(|arg| String::from(*arg)).collect(),
    }
}

#[test]
fn pipeline_builds_from_stages() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo"), String::from("привет")],
        vec![String::from("sort")],
    ])
    .expect("конвейер");
    assert_eq!(
        pipeline.stages,
        vec![stage("echo", &["привет"]), stage("sort", &[])]
    );
}

#[test]
fn connections_count_between_stages() {
    let pipeline = Pipeline::from_args(vec![
        vec![String::from("echo")],
        vec![String::from("sort")],
        vec![String::from("uniq")],
    ])
    .expect("конвейер");
    assert_eq!(pipeline.connections(), 2);
}

#[test]
fn empty_pipeline_is_an_error() {
    assert!(Pipeline::from_args(Vec::new()).is_err());
}
