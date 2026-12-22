//! Тесты к задачам урока 18.2. «Профилирование».

use super::*;

#[test]
fn count_string_allocs_makes_lines() {
    let lines = count_string_allocs(5);
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[0], "строка 0");
    assert_eq!(lines[4], "строка 4");
}

#[test]
fn build_output_concatenates() {
    assert_eq!(build_output(5), "aaaaa");
    assert_eq!(build_output(0), "");
}

#[test]
fn find_duplicates_keeps_unique_results() {
    let data = [1, 2, 2, 3, 3, 3];
    assert_eq!(find_duplicates(&data), vec![2, 3]);
    let unique = [1, 2, 3];
    assert!(find_duplicates(&unique).is_empty());
}

#[test]
fn selection_sorts_ascending() {
    let mut data = [3, 1, 2];
    selection_sort(&mut data);
    assert_eq!(data, [1, 2, 3]);
    let mut one = [7];
    selection_sort(&mut one);
    assert_eq!(one, [7]);
}

#[test]
fn serialized_size_counts_lengths_and_prefixes() {
    let items = vec![String::from("ab"), String::from("мёд")];
    assert_eq!(total_serialized_size(&items), 16);
    assert_eq!(total_serialized_size(&[]), 0);
}
