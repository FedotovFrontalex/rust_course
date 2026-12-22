//! Эталонные решения задач урока 14.1. `macro_rules!`.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

// Задача 1. Возвращает квадрат выражения.
#[allow(unused_macros)]
macro_rules! square {
    ($value:expr) => {
        ($value) * ($value)
    };
}

// Задача 2. Возвращает наибольшее из одного или нескольких значений.
#[allow(unused_macros)]
macro_rules! my_max {
    ($only:expr $(,)?) => { $only };
    ($first:expr $(, $rest:expr)+ $(,)?) => {{
        let mut largest = $first;
        $(if largest < $rest {
            largest = $rest;
        })*
        largest
    }};
}

// Задача 3. Собирает пары чисел в вектор.
#[allow(unused_macros)]
macro_rules! pairs {
    ($(($key:expr, $value:expr)),* $(,)?) => {
        vec![$(($key, $value)),*]
    };
}

// Задача 4. Проверяет, что значение лежит в границах включительно.
#[allow(unused_macros)]
macro_rules! assert_between {
    ($value:expr, $min:expr, $max:expr) => {{
        let value = $value;
        let min = $min;
        let max = $max;
        if !(min..=max).contains(&value) {
            panic!(
                "assertion failed: {} не входит в диапазон {}..={}",
                stringify!($value),
                stringify!($min),
                stringify!($max)
            );
        }
    }};
}

// Задача 5 со звёздочкой. Собирает строки таблицы в вектор векторов.
#[allow(unused_macros)]
macro_rules! table {
    ($([$($cell:expr),* $(,)?]),* $(,)?) => {
        vec![$(vec![$($cell),*]),*]
    };
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
