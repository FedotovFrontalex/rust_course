//! Тесты к задачам урока 9.1.

use super::*;

#[test]
fn quote_measures_itself() {
    let quote = Quote::new("кот пёс");
    assert_eq!(quote.len(), 7);
    assert!(!quote.is_empty());
    assert!(Quote::new("").is_empty());
}

#[test]
fn quote_checks_prefix_and_lists_words() {
    let quote = Quote::new("кот пёс бык");
    assert!(quote.starts_with("кот"));
    assert!(!quote.starts_with("пёс"));
    assert_eq!(quote.words(), ["кот", "пёс", "бык"]);
    assert_eq!(Quote::new("  ").words(), Vec::<&str>::new());
}

#[test]
fn words_outlive_the_quote() {
    let source = String::from("кот пёс");
    let quote = Quote::new(&source);
    let words = quote.words();
    drop(quote);
    assert_eq!(words, ["кот", "пёс"]);
}

#[test]
fn pair_compares_and_returns_long_lived_references() {
    let left = String::from("длинная строка");
    let right = String::from("короткая");
    let pair = Pair {
        left: &left,
        right: &right,
    };
    assert_eq!(pair.longer(), "длинная строка");
    let saved = pair.left();
    drop(pair);
    assert_eq!(saved, "длинная строка");
}

#[test]
fn notes_own_and_quotes_borrow() {
    let note = make_note("заметка");
    assert_eq!(note.text, "заметка");
    let view = borrow(&note);
    assert_eq!(view.text, "заметка");
}

#[test]
fn line_helpers_filter_and_find() {
    let lines = ["кот", "пёсик", "бык", "лошадка"];
    assert_eq!(filter_lines(&lines, 4), ["пёсик", "лошадка"]);
    assert_eq!(longest(&lines), Some("лошадка"));
    assert_eq!(longest(&[]), None);
}
