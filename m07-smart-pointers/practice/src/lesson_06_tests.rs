//! Тесты к задачам урока 7.6.

use super::*;

fn names_of(texts: &[&str]) -> Vec<String> {
    let mut names = Vec::new();
    for text in texts {
        names.push(String::from(*text));
    }
    names
}

#[test]
fn clicks_counts_and_resets() {
    let clicks = Clicks::new();
    assert_eq!(clicks.total(), 0);
    clicks.click();
    clicks.click();
    clicks.click();
    assert_eq!(clicks.total(), 3);
    assert_eq!(clicks.reset(), 3);
    assert_eq!(clicks.total(), 0);
}

#[test]
fn limits_are_set_once() {
    let limits = Limits::new();
    assert_eq!(limits.max(), None);
    assert_eq!(limits.set_max(100), Ok(()));
    assert_eq!(limits.set_max(200), Err(200));
    assert_eq!(limits.max(), Some(100));
}

#[test]
fn tidy_name_borrows_when_there_is_nothing_to_trim() {
    assert!(matches!(tidy_name("кот"), Cow::Borrowed(_)));
    assert_eq!(tidy_name("кот"), "кот");
}

#[test]
fn tidy_name_owns_the_trimmed_copy() {
    let trimmed = tidy_name("  кот  ");
    assert!(matches!(trimmed, Cow::Owned(_)));
    assert_eq!(trimmed, "кот");
}

#[test]
fn words_are_counted_and_looked_up() {
    assert_eq!(word_count(), 3);
    assert!(has_word("пёс"));
    assert!(!has_word("слон"));
}

#[test]
fn document_counts_reads() {
    let document = Document::new("Отчёт");
    assert_eq!(document.title(), "Отчёт");
    assert_eq!(document.title(), "Отчёт");
    assert_eq!(document.reads.get(), 2);
}

#[test]
fn document_sets_reviewers_once() {
    let document = Document::new("Отчёт");
    assert_eq!(document.reviewers(), Vec::<String>::new());
    assert!(document.set_reviewers(names_of(&["Анна", "Борис"])));
    assert!(!document.set_reviewers(names_of(&["Вера"])));
    assert_eq!(document.reviewers(), names_of(&["Анна", "Борис"]));
}
