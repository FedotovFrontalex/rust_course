//! Тесты к задачам урока 18.6. «Память и раскладка».

use super::*;

#[test]
fn type_size_reports_bytes() {
    assert_eq!(type_size::<u64>(), 8);
    assert_eq!(type_size::<bool>(), 1);
    assert_eq!(type_size::<String>(), 24);
}

#[test]
fn good_order_is_smaller() {
    assert_eq!(std::mem::size_of::<BadOrder>(), 24);
    assert_eq!(std::mem::size_of::<GoodOrder>(), 16);
}

#[test]
fn option_bool_fits_in_one_byte() {
    assert!(niche_works());
}

#[test]
fn pad_to_alignment_rounds_up() {
    assert_eq!(pad_to_alignment(28, 8), 32);
    assert_eq!(pad_to_alignment(24, 8), 24);
    assert_eq!(pad_to_alignment(4, 8), 8);
    assert_eq!(pad_to_alignment(0, 8), 0);
}

#[test]
fn aos_and_soa_sums_match() {
    let points = vec![Point { x: 1.5, y: 2.0 }, Point { x: 2.5, y: 3.0 }];
    let xs = vec![1.5, 2.5];
    assert_eq!(sum_x_points(&points), sum_x_soa(&xs));
    assert_eq!(sum_x_soa(&xs), 4.0);
}
