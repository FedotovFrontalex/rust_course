//! Интеграционные тесты к задачам урока 10.2: доступ только через открытый
//! интерфейс, как из постороннего крейта.
//!
//! Проверка из папки `practice`: `cargo test --test lesson_02`.

#[cfg(feature = "solutions")]
use m10_practice::solutions::lesson_02 as under_test;
#[cfg(not(feature = "solutions"))]
use m10_practice::lesson_02 as under_test;

mod common;

use under_test::Index;

#[test]
fn search_finds_documents_case_insensitively() {
    let mut index = Index::new();
    index.add("кот", "Кот спит на диване");
    index.add("пёс", "Пёс лает на кота");

    assert_eq!(index.search("кот"), ["кот"]);
    assert_eq!(index.search("НА"), ["кот", "пёс"]);
    assert_eq!(index.search("лошадка"), Vec::<&str>::new());
}

#[test]
fn same_document_is_listed_once() {
    let mut index = Index::new();
    index.add("отчёт", "итог год итог");

    assert_eq!(index.search("итог"), ["отчёт"]);
    assert_eq!(index.word_count(), 2);
}

#[test]
fn shared_corpus_builds_the_same_index() {
    let mut index = Index::new();
    for (document, text) in common::corpus() {
        index.add(document, text);
    }

    assert_eq!(index.word_count(), common::distinct_words());
    assert!(!index.is_empty());
    assert_eq!(index.search("пёс"), ["первый", "второй"]);
}

#[test]
fn empty_index_has_no_words() {
    let index = Index::new();

    assert!(index.is_empty());
    assert_eq!(index.word_count(), 0);
    assert_eq!(index.search("кот"), Vec::<&str>::new());
}

#[test]
fn starred_most_common_word() {
    let mut index = Index::new();
    index.add("отчёт", "итог год итог");
    index.add("план", "год план");

    assert_eq!(index.most_common(), Some("год"));

    assert_eq!(Index::new().most_common(), None);
}
