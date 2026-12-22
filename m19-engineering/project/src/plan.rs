//! Шаги релиза после выбора номера версии (уроки 19.1–19.4).

/// Шаги выпуска версии: проверка совместимости, публикация, тег.
pub fn release_steps(next: &str) -> Vec<String> {
    vec![
        String::from("cargo semver-checks"),
        String::from("cargo publish --dry-run"),
        String::from("cargo publish"),
        format!("git tag v{next}"),
        String::from("git push --tags"),
    ]
}
