//! Тесты к задачам урока 19.2. «Публикация крейта».

use super::*;

#[test]
fn package_filename_keeps_hyphens() {
    assert_eq!(
        package_filename("parser-opt", "1.2.0"),
        "parser-opt-1.2.0.crate"
    );
}

#[test]
fn metadata_complete_reports_missing_fields() {
    assert_eq!(metadata_complete(true, true), "можно публиковать");
    assert_eq!(
        metadata_complete(false, false),
        "добавьте description и license"
    );
    assert_eq!(metadata_complete(false, true), "добавьте description");
    assert_eq!(metadata_complete(true, false), "добавьте license");
}

#[test]
fn changelog_entry_builds_section() {
    let changes = ["добавили parse_v2", "пометили parse устаревшим"];
    assert_eq!(
        changelog_entry("1.2.0", "2026-12-21", &changes),
        "## [1.2.0] — 2026-12-21\n- добавили parse_v2\n- пометили parse устаревшим\n"
    );
}

#[test]
fn docs_link_points_to_docsrs() {
    assert_eq!(
        docs_link("parser-opt", "1.2.0"),
        "https://docs.rs/parser-opt/1.2.0"
    );
}

#[test]
fn package_issues_lists_size_and_files() {
    let files = [".env", "src/lib.rs", "secret_key.txt"];
    assert_eq!(
        package_issues(&files, 12000, 10240),
        vec![
            String::from("размер 12000 KB превышает лимит 10240 KB"),
            String::from("лишний файл .env"),
            String::from("лишний файл secret_key.txt"),
        ]
    );
    assert!(package_issues(&["src/lib.rs"], 100, 10240).is_empty());
}
