//! Эталонные решения задач урока 20.2. «Классические паттерны».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_02`.

/// Задача 1. Сборка строки запроса.
pub fn request_query(base: &str, params: &[(&str, &str)]) -> String {
    if params.is_empty() {
        return String::from(base);
    }
    let pairs: Vec<String> = params
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{base}?{}", pairs.join("&"))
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
pub fn collect_filtered(items: &[i32], f: &dyn Filter) -> Vec<i32> {
    items
        .iter()
        .filter(|x| f.keep(**x))
        .copied()
        .collect()
}

/// Задача 3. Состояния заказа — дано.
#[derive(Debug, PartialEq)]
pub enum OrderState {
    Draft,
    Paid,
    Shipped,
}

/// Задача 3. Переход состояния.
pub fn advance(state: &OrderState) -> OrderState {
    match state {
        OrderState::Draft => OrderState::Paid,
        OrderState::Paid => OrderState::Shipped,
        OrderState::Shipped => OrderState::Shipped,
    }
}

/// Задача 4. Сумма через канал.
pub fn sum_over_channel(values: &[i32]) -> i32 {
    let (tx, rx) = std::sync::mpsc::channel();
    let slice = Vec::from(values);
    let producer = std::thread::spawn(move || {
        for value in slice {
            tx.send(value).expect("канал");
        }
    });
    let mut total = 0;
    for value in rx {
        total += value;
    }
    producer.join().expect("поток");
    total
}

/// Задача 5 со звёздочкой. Дерево JSON — дано.
#[derive(Debug, PartialEq)]
pub enum Json {
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
}

/// Задача 5 со звёздочкой. Числа в дереве.
pub fn count_numbers(json: &Json) -> usize {
    match json {
        Json::Num(_) => 1,
        Json::Str(_) => 0,
        Json::Arr(items) => items.iter().map(count_numbers).sum(),
    }
}

#[cfg(test)]
#[path = "../lesson_02_tests.rs"]
mod tests;
