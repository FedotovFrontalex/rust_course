//! Задачи урока 20.2. «Классические паттерны».
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.
//!
//! Строитель, стратегии и каналы — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Сборка строки запроса.
#[allow(unused_variables)]
pub fn request_query(base: &str, params: &[(&str, &str)]) -> String {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Типаж стратегии — дан.
pub trait Filter {
    fn keep(&self, x: i32) -> bool;
}

/// Задача 2. Фильтр чётных — дан.
pub struct EvenFilter;

impl Filter for EvenFilter {
    fn keep(&self, x: i32) -> bool {
        x % 2 == 0
    }
}

/// Задача 2. Отбор по стратегии.
#[allow(unused_variables)]
pub fn collect_filtered(items: &[i32], f: &dyn Filter) -> Vec<i32> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Состояния заказа — дано.
#[derive(Debug, PartialEq)]
pub enum OrderState {
    Draft,
    Paid,
    Shipped,
}

/// Задача 3. Переход состояния.
#[allow(unused_variables)]
pub fn advance(state: &OrderState) -> OrderState {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Сумма через канал.
#[allow(unused_variables)]
pub fn sum_over_channel(values: &[i32]) -> i32 {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Дерево JSON — дано.
#[derive(Debug, PartialEq)]
pub enum Json {
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
}

/// Задача 5 со звёздочкой. Числа в дереве.
#[allow(unused_variables)]
pub fn count_numbers(json: &Json) -> usize {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
