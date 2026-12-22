//! Тесты к практическим задачам экзамена по модулю 1.

use super::*;

#[test]
fn fizz_buzz_covers_all_cases() {
    assert_eq!(fizz_buzz(15), "FizzBuzz");
    assert_eq!(fizz_buzz(9), "Fizz");
    assert_eq!(fizz_buzz(10), "Buzz");
    assert_eq!(fizz_buzz(7), "7");
    assert_eq!(fizz_buzz(1), "1");
}

#[test]
fn max_of_three_finds_the_largest() {
    assert_eq!(max_of_three(1, 5, 3), 5);
    assert_eq!(max_of_three(-1, -5, -3), -1);
    assert_eq!(max_of_three(2, 2, 2), 2);
    assert_eq!(max_of_three(4, 4, 1), 4);
}

#[test]
fn digit_sum_adds_all_digits() {
    assert_eq!(digit_sum(0), 0);
    assert_eq!(digit_sum(9), 9);
    assert_eq!(digit_sum(1234), 10);
}
