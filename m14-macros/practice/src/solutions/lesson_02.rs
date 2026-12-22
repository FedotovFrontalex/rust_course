//! Эталонные решения задач урока 14.2. Гигиена, рекурсия и отладка.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

// Задача 1. Меняет значения двух переменных местами.
#[allow(unused_macros)]
macro_rules! swap {
    ($first:ident, $second:ident) => {{
        let temp = $first;
        $first = $second;
        $second = temp;
    }};
}

// Задача 2. Возвращает сумму квадратов списка выражений.
#[allow(unused_macros)]
macro_rules! sum_squares {
    () => { 0 };
    ($only:expr $(,)?) => { $only * $only };
    ($first:expr $(, $rest:expr)+ $(,)?) => { $first * $first + sum_squares!($($rest),*) };
}

// Задача 3. Проверяет, что все аргументы равны.
#[allow(unused_macros)]
macro_rules! all_equal {
    ($first:expr, $second:expr $(,)?) => { $first == $second };
    ($first:expr, $second:expr $(, $rest:expr)+ $(,)?) => {
        $first == $second && all_equal!($second $(, $rest)*)
    };
}

// Задача 4. На время выполняет тело с другим значением переменной.
#[allow(unused_macros)]
macro_rules! with_value {
    ($variable:ident, $value:expr, $body:block) => {{
        let saved = $variable;
        $variable = $value;
        let result = $body;
        $variable = saved;
        result
    }};
}

// Задача 5 со звёздочкой. Складывает числа во вложенных списках.
#[allow(unused_macros)]
macro_rules! sum_nested {
    () => { 0 };
    ([$($head:tt)*]) => { sum_nested!($($head)*) };
    ([$($head:tt)*] $($rest:tt)+) => { sum_nested!($($head)*) + sum_nested!($($rest)*) };
    ($first:literal) => { $first };
    ($first:literal $($rest:tt)+) => { $first + sum_nested!($($rest)*) };
    (, $($rest:tt)+) => { sum_nested!($($rest)*) };
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
