//! Тесты плана релиза.

use release_kit::{asset_names, changelog_entry, next_version, release_steps, tag_for};

#[test]
fn next_version_bumps_by_kind() {
    assert_eq!(next_version("1.2.3", true, false).expect("номер"), "2.0.0");
    assert_eq!(next_version("1.2.3", false, true).expect("номер"), "1.3.0");
    assert_eq!(next_version("1.2.3", false, false).expect("номер"), "1.2.4");
}

#[test]
fn bad_version_is_an_error() {
    assert!(next_version("один.2.3", true, false).is_err());
    assert!(next_version("1.2", true, false).is_err());
}

#[test]
fn tag_matches_version() {
    assert_eq!(tag_for("1.3.0"), "v1.3.0");
}

#[test]
fn changelog_entry_builds_section() {
    let changes = ["добавили parse_v2"];
    assert_eq!(
        changelog_entry("1.3.0", "2026-12-21", &changes),
        "## [1.3.0] — 2026-12-21\n- добавили parse_v2\n"
    );
}

#[test]
fn release_steps_end_with_tag_and_push() {
    let steps = release_steps("1.3.0");
    assert_eq!(
        steps.first().map(String::as_str),
        Some("cargo semver-checks")
    );
    assert!(steps.iter().any(|step| step == "git tag v1.3.0"));
    assert_eq!(steps.last().map(String::as_str), Some("git push --tags"));
}

#[test]
fn asset_names_cover_targets() {
    let targets = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-musl"];
    let names = asset_names("demo", "1.3.0", &targets);
    assert_eq!(names.len(), 2);
    assert!(names.contains(&String::from("demo-1.3.0-x86_64-pc-windows-msvc.zip")));
    assert!(names.contains(&String::from("demo-1.3.0-x86_64-unknown-linux-musl.zip")));
}
