//! Тесты к задачам урока 8.1.

use super::shop::{prices, receipts, stock, summary};

#[test]
fn prices_add_vat_and_apply_discount() {
    assert_eq!(prices::with_vat(100), 120);
    assert_eq!(prices::discounted(200, 25), 150);
    assert_eq!(prices::discounted(100, 0), 100);
}

#[test]
fn stock_sums_and_finds_shortages() {
    assert_eq!(stock::total(&[2, 5, 1]), 8);
    assert_eq!(stock::total(&[]), 0);
    assert!(stock::is_short(&[2, 5, 1], 2));
    assert!(!stock::is_short(&[2, 5, 1], 1));
    assert!(!stock::is_short(&[], 1));
}

#[test]
fn receipts_line_shows_old_and_new_price() {
    assert_eq!(
        receipts::line(200, 25),
        "Было 200, скидка 25%, к оплате 150"
    );
}

#[test]
fn audit_adds_reserve_to_parent_total() {
    assert_eq!(stock::audit::total_with_reserve(&[2, 5, 1]), 18);
    assert_eq!(stock::audit::total_with_reserve(&[]), 10);
}

#[test]
fn summary_prices_the_basket() {
    assert_eq!(summary::basket(&[2, 5, 1], 100, 10), 720);
}
