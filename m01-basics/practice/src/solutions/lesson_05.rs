//! Эталонные решения задач урока 1.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1.
pub fn ticket_price(age: u32) -> u32 {
    if age < 7 {
        0
    } else if age < 18 {
        100
    } else {
        300
    }
}

/// Задача 2.
pub fn sign(n: i32) -> i32 {
    if n > 0 {
        1
    } else if n < 0 {
        -1
    } else {
        0
    }
}

/// Задача 3.
pub fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for &number in numbers {
        total = total + number;
    }
    total
}

/// Задача 4.
pub fn count_even(numbers: &[u32]) -> u32 {
    let mut count = 0;
    for &number in numbers {
        if number % 2 != 0 {
            continue;
        }
        count = count + 1;
    }
    count
}

/// Задача 5.
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for number in 1..=n {
        total = total + number;
    }
    total
}

/// Задача 6.
pub fn first_over(numbers: &[u32], limit: u32) -> u32 {
    let mut found = 0;
    for &number in numbers {
        if number > limit {
            found = number;
            break;
        }
    }
    found
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
