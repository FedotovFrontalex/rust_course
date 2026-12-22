//! Эталонные решения задач урока 6.2.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1.
pub fn transform(values: &[i32], change: impl Fn(i32) -> i32) -> Vec<i32> {
    let mut result = Vec::new();
    for value in values {
        result.push(change(*value));
    }
    result
}

/// Задача 2.
pub fn run_n(times: usize, mut action: impl FnMut(usize)) {
    for index in 0..times {
        action(index);
    }
}

/// Задача 3.
pub fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    move |value| value + base
}

/// Задача 4.
pub fn make_counter(start: usize) -> impl FnMut() -> usize {
    let mut current = start;
    move || {
        let value = current;
        current += 1;
        value
    }
}

/// Задача 5.
pub fn split_by<T: Clone>(items: &[T], check: impl Fn(&T) -> bool) -> (Vec<T>, Vec<T>) {
    let mut passed = Vec::new();
    let mut rest = Vec::new();
    for item in items {
        if check(item) {
            passed.push(item.clone());
        } else {
            rest.push(item.clone());
        }
    }
    (passed, rest)
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
