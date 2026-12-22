//! Эталонные решения практических задач экзамена по модулю 1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1.
pub fn fizz_buzz(n: u32) -> String {
    if n % 3 == 0 && n % 5 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        format!("{n}")
    }
}

/// Задача 2.
pub fn max_of_three(first: i32, second: i32, third: i32) -> i32 {
    if first >= second && first >= third {
        first
    } else if second >= third {
        second
    } else {
        third
    }
}

/// Задача 3.
pub fn digit_sum(n: u32) -> u32 {
    let mut remaining = n;
    let mut sum = 0;
    while remaining > 0 {
        sum = sum + remaining % 10;
        remaining = remaining / 10;
    }
    sum
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
