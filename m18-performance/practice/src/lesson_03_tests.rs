//! Тесты к задачам урока 18.3.

use super::*;

#[test]
fn csv_with_headers_and_rows() {
    let headers = ["имя", "возраст"];
    let rows = vec![vec!["анна", "25"]];
    let csv = build_csv(&headers, &rows);
    assert_eq!(csv, "имя,возраст\nанна,25\n");
}

#[test]
fn csv_with_empty_rows() {
    let csv = build_csv(&["a"], &[]);
    assert_eq!(csv, "a\n");
}

#[test]
fn repeated_patterns() {
    assert_eq!(repeated("ab", 3), "ababab");
    assert_eq!(repeated("", 5), "");
    assert_eq!(repeated("x", 1), "x");
}

#[test]
fn midpoint_of_two_points() {
    let result = midpoint(&[0.0, 0.0], &[2.0, 4.0]);
    assert_eq!(result.as_slice(), &[1.0, 2.0]);
}

#[test]
fn even_squares_of_values() {
    assert_eq!(even_squares(&[1, 2, 3, 4]), [4, 16]);
    assert_eq!(even_squares(&[1, 3]), Vec::<u32>::new());
    assert_eq!(even_squares(&[2]), [4]);
}

#[test]
fn dedup_preserves_first_appearance_order() {
    assert_eq!(dedup_preserve_order(&[3, 1, 2, 3, 1]), [3, 1, 2]);
    assert_eq!(dedup_preserve_order(&[1, 2, 3]), [1, 2, 3]);
    assert_eq!(dedup_preserve_order(&[]), Vec::<u32>::new());
}
