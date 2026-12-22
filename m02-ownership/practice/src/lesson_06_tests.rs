//! Тесты к задачам урока 2.6.

use super::*;

#[test]
fn char_count_counts_characters_not_bytes() {
    assert_eq!(char_count("привет"), 6);
    assert_eq!(char_count(""), 0);
    assert_eq!(char_count("кот"), 3);
}

#[test]
fn shout_returns_uppercase_with_sign() {
    assert_eq!(shout("тишина"), "ТИШИНА!");
    assert_eq!(shout("Стоп"), "СТОП!");
    assert_eq!(shout(""), "!");
}

#[test]
fn word_count_counts_words() {
    assert_eq!(word_count("Быстрая бурая лиса"), 3);
    assert_eq!(word_count(""), 0);
    assert_eq!(word_count("  много   пробелов  "), 2);
    assert_eq!(word_count("одно"), 1);
}

#[test]
fn replace_spaces_replaces_spaces_only() {
    assert_eq!(replace_spaces("кот пёс кит"), "кот_пёс_кит");
    assert_eq!(replace_spaces(""), "");
    assert_eq!(replace_spaces("без пробелов"), "без_пробелов");
}

#[test]
fn count_vowels_ignores_case() {
    assert_eq!(count_vowels("Программирование"), 7);
    assert_eq!(count_vowels("Rust"), 1);
    assert_eq!(count_vowels("бвгй"), 0);
    assert_eq!(count_vowels(""), 0);
}
