//! Тесты к задаче 4 урока 14.6: функция вместо макроса.

use super::clamp;

#[test]
fn clamp_cuts_off_values_above_the_range() {
    assert_eq!(clamp(15, 0, 10), 10);
}

#[test]
fn clamp_cuts_off_values_below_the_range() {
    assert_eq!(clamp(-5, 0, 10), 0);
}

#[test]
fn clamp_keeps_values_inside_the_range() {
    assert_eq!(clamp(7, 0, 10), 7);
}

#[test]
fn clamp_works_with_any_ordered_type() {
    assert_eq!(clamp("m", "a", "k"), "k");
}
