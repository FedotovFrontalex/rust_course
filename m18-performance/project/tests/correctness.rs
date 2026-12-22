//! Тесты корректности обеих версий парсера.

use parser_opt::{parse_optimized, parse_original};

#[test]
fn both_versions_parse_simple_text() {
    let text = "key = value
# комментарий
name = test";
    let original = parse_original(text).expect("исходный");
    let optimized = parse_optimized(text).expect("оптимизированный");
    assert_eq!(original, optimized);
    assert_eq!(original.len(), 2);
}

#[test]
fn both_versions_reject_missing_separator() {
    let text = "no separator here";
    assert!(parse_original(text).is_err());
    assert!(parse_optimized(text).is_err());
}

#[test]
fn both_versions_reject_empty_key() {
    let text = "= value";
    assert!(parse_original(text).is_err());
    assert!(parse_optimized(text).is_err());
}

#[test]
fn large_text_gives_same_results() {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();
    let original = parse_original(&text).expect("исходный");
    let optimized = parse_optimized(&text).expect("оптимизированный");
    assert_eq!(original, optimized);
}
