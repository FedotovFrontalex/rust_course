//! Задачи урока 10.6. Статический анализ.
//!
//! Код в задачах работает правильно, но Clippy возражает против его формы.
//! Поведение сохраняют тесты, форму исправляет команда `cargo clippy --lib`.
//!
//! Проверка из папки `practice`: `cargo clippy --lib`, затем `cargo test lesson_06`.

/// Задача 1. Сумма чисел.
///
/// Clippy: `clippy::ptr_arg` и `clippy::needless_range_loop`.
pub fn total(values: &Vec<u32>) -> u32 {
    let mut sum = 0;
    for index in 0..values.len() {
        sum += values[index];
    }
    sum
}

/// Склад чисел.
#[derive(Debug)]
pub struct Stack {
    items: Vec<u32>,
}

impl Stack {
    /// Задача 2. Пустой склад.
    ///
    /// Clippy: `clippy::new_without_default`.
    pub fn new() -> Self {
        Stack {
            items: Vec::new(),
        }
    }

    /// Задача 2. Число элементов на складе.
    ///
    /// Clippy: `clippy::len_without_is_empty`.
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

impl Money {
    /// Задача 3. Сложение двух сумм.
    ///
    /// Clippy: `clippy::should_implement_trait`.
    pub fn add(&self, other: &Self) -> Self {
        Money {
            rubles: self.rubles + other.rubles,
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

/// Задача 4. Превращение пароля в строку.
///
/// Clippy: `clippy::from_over_into`.
impl Into<String> for Password {
    fn into(self) -> String {
        self.0
    }
}

/// Счётчик.
#[derive(Debug)]
pub struct Counter {
    value: u32,
}

impl Counter {
    /// Задача 5 со звёздочкой. Равен ли счётчик нулю.
    ///
    /// Clippy: `clippy::wrong_self_convention`.
    pub fn is_zero(self) -> bool {
        self.value == 0
    }

    /// Задача 5 со звёздочкой. Запись числа.
    ///
    /// Clippy: `clippy::wrong_self_convention`.
    pub fn to_text(self) -> String {
        self.value.to_string()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
