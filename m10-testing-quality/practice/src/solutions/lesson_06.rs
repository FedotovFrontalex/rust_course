//! Эталонные решения задач урока 10.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.
//! Предупреждений Clippy здесь нет: `cargo clippy --features solutions --lib`.

/// Задача 1. Срез вместо вектора, итератор вместо индексов.
pub fn total(values: &[u32]) -> u32 {
    values.iter().sum()
}

/// Склад чисел.
#[derive(Debug, Default)]
pub struct Stack {
    items: Vec<u32>,
}

impl Stack {
    /// Пустой склад; `Default` для него даёт атрибут `derive`.
    pub fn new() -> Self {
        Stack::default()
    }

    /// Задача 2. Пуст ли склад — пара к методу `len`.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Число элементов на складе.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Кладёт число на склад.
    pub fn push(&mut self, value: u32) {
        self.items.push(value);
    }

    /// Снимает верхнее число или возвращает `None`, если склад пуст.
    pub fn pop(&mut self) -> Option<u32> {
        self.items.pop()
    }
}

/// Денежная сумма в рублях.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    /// Количество рублей.
    pub rubles: i64,
}

/// Задача 3. Сложение живёт в типаже `Add` и даёт оператор `+`.
impl std::ops::Add for Money {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Money {
            rubles: self.rubles + rhs.rubles,
        }
    }
}

/// Пароль, который хранится строкой.
pub struct Password(String);

impl Password {
    /// Создаёт пароль из текста.
    pub fn new(text: &str) -> Self {
        Password(String::from(text))
    }

    /// Проверяет пароль.
    pub fn matches(&self, attempt: &str) -> bool {
        self.0 == attempt
    }
}

/// Задача 4. `From` даёт `Into` автоматически.
impl From<Password> for String {
    fn from(password: Password) -> Self {
        password.0
    }
}

/// Счётчик.
#[derive(Debug)]
pub struct Counter {
    value: u32,
}

impl Counter {
    /// Задача 5 со звёздочкой. Равен ли счётчик нулю.
    pub fn is_zero(&self) -> bool {
        self.value == 0
    }

    /// Задача 5 со звёздочкой. Запись числа.
    pub fn to_text(&self) -> String {
        self.value.to_string()
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
