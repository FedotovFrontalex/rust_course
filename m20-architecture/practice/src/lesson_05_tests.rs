//! Тесты к задачам урока 20.5. «Границы крейтов».

use super::*;

#[test]
fn member_count_takes_the_list() {
    let members = ["domain", "storage-sqlite", "server"];
    assert_eq!(member_count(&members), 3);
    assert_eq!(member_count(&[]), 0);
}

#[test]
fn optional_dep_formats_manifest_line() {
    assert_eq!(
        optional_dep("serde", "1.0"),
        "serde = { version = \"1.0\", optional = true }"
    );
}

#[test]
fn default_feature_line_builds_list() {
    let features = ["json", "sqlite"];
    assert_eq!(
        default_feature_line(&features),
        "default = [\"json\", \"sqlite\"]"
    );
    assert_eq!(default_feature_line(&[]), "default = []");
}

#[test]
fn visibility_check_classifies_items() {
    assert_eq!(
        visibility_check("pub fn parse"),
        "публичный API: часть контракта версии"
    );
    assert_eq!(
        visibility_check("pub(crate) fn parse"),
        "внутренний: версия не обещает"
    );
    assert_eq!(visibility_check("fn parse"), "приватный: только модуль");
    assert_eq!(
        visibility_check("macro_rules! parse"),
        "неизвестный модификатор"
    );
}

#[test]
fn affected_crates_unifies_features() {
    let table = [
        ("serde", &["derive"] as &[&str]),
        ("json", &["serde", "core"]),
    ];
    assert_eq!(
        affected_crates("serde", &table),
        vec![String::from("serde"), String::from("json")]
    );
    assert!(affected_crates("нет", &table).is_empty());
}
