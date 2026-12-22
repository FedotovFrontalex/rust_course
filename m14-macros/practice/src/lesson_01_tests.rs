//! Тесты к задачам урока 14.1: `macro_rules!`.

#[test]
fn square_parenthesizes_the_whole_expression() {
    assert_eq!(square!(1 + 2), 9);
    assert_eq!(square!(2 * 3), 36);
}

#[test]
fn square_works_for_negative_numbers() {
    assert_eq!(square!(-4), 16);
}

#[test]
fn square_works_for_fractions() {
    assert_eq!(square!(0.5), 0.25);
}

#[test]
fn my_max_accepts_a_single_value() {
    assert_eq!(my_max!(3), 3);
}

#[test]
fn my_max_finds_the_largest_value() {
    assert_eq!(my_max!(3, 9, 2, 7), 9);
}

#[test]
fn my_max_accepts_a_trailing_comma() {
    assert_eq!(my_max!(4, 8,), 8);
}

#[test]
fn my_max_works_with_fractions() {
    assert_eq!(my_max!(1.5, 0.5, 1.25), 1.5);
}

#[test]
fn pairs_builds_a_vector_of_pairs() {
    assert_eq!(pairs!((1, 2), (3, 4)), vec![(1, 2), (3, 4)]);
}

#[test]
fn pairs_accepts_a_trailing_comma() {
    assert_eq!(pairs!((5, 6),), vec![(5, 6)]);
}

#[test]
fn pairs_accepts_no_pairs_at_all() {
    let empty: Vec<(i32, i32)> = pairs!();

    assert!(empty.is_empty());
}

#[test]
fn assert_between_passes_inside_the_range() {
    assert_between!(5, 0, 10);
    assert_between!(0, 0, 10);
    assert_between!(10, 0, 10);
}

#[test]
#[should_panic(expected = "assertion failed: 7 * 3")]
fn assert_between_reports_the_expression_as_written() {
    assert_between!(7 * 3, 0, 10);
}

#[test]
#[should_panic(expected = "не входит в диапазон 0..=10")]
fn assert_between_names_the_range() {
    assert_between!(-1, 0, 10);
}

#[test]
fn table_builds_a_vector_of_rows() {
    let values = table![[1, 2, 3], [4, 5], [6]];

    assert_eq!(values, vec![vec![1, 2, 3], vec![4, 5], vec![6]]);
}

#[test]
fn table_keeps_an_empty_row() {
    let values = table![[1, 2], []];

    assert_eq!(values, vec![vec![1, 2], vec![]]);
}

#[test]
fn table_accepts_an_empty_table() {
    let values: Vec<Vec<i32>> = table![];

    assert!(values.is_empty());
}
