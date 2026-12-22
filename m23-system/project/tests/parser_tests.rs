//! Тесты разбора строк shell.

use mini_shell::{split_pipeline, strip_comment, ParseError};

#[test]
fn split_pipeline_separates_stages() {
    let stages = split_pipeline("sort | uniq -c").expect("конвейер");
    assert_eq!(stages.len(), 2);
    assert_eq!(stages[0], vec![String::from("sort")]);
    assert_eq!(stages[1], vec![String::from("uniq"), String::from("-c")]);
}

#[test]
fn split_pipeline_rejects_empty_stage() {
    assert_eq!(split_pipeline("sort || uniq"), Err(ParseError::EmptyStage));
}

#[test]
fn strip_comment_cuts_after_hash() {
    assert_eq!(strip_comment("ls -la # список"), "ls -la ");
    assert_eq!(strip_comment("ls -la"), "ls -la");
}
