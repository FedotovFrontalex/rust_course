//! Задачи урока 20.3. «Идиомы языка».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Typestate, гарды и расширения — без сети, без зависимостей.
//! Задача 5 — со звёздочкой.

/// Задача 1. Стадии заказа — дано.
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Stage {
    Draft,
    Paid,
    Shipped,
}

/// Задача 1. Допустимый переход.
#[allow(unused_variables)]
pub fn valid_transition(from: Stage, to: Stage) -> bool {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Гард области — дан.
pub struct ScopeGuard<'a> {
    log: &'a mut Vec<String>,
}

/// Задача 2. Доступ к логу под гардом — дан.
impl ScopeGuard<'_> {
    pub fn log(&mut self) -> &mut Vec<String> {
        self.log
    }
}

/// Задача 2. Освобождение в Drop — дано.
impl Drop for ScopeGuard<'_> {
    fn drop(&mut self) {
        self.log.push(String::from("конец"));
    }
}

/// Задача 2. Тело работы — дано.
pub fn work(log: &mut Vec<String>) {
    log.push(String::from("работа"));
}

/// Задача 2. Зона с гардом.
pub fn scope_work(log: &mut Vec<String>) {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Типаж-расширение — дан.
pub trait TextExt {
    fn shout(&self) -> String;
}

/// Задача 3. Расширение строк.
impl TextExt for str {
    fn shout(&self) -> String {
        // TODO: решите задачу 3
        todo!("решите задачу 3")
    }
}

/// Задача 4. Перечисление фигур — дано.
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle(f64),
    Square(f64),
}

/// Задача 4. Типаж площади — дан.
pub trait Area {
    fn area(&self) -> f64;
}

/// Задача 4. Диспетчеризация перечислением.
impl Area for Shape {
    fn area(&self) -> f64 {
        // TODO: решите задачу 4
        todo!("решите задачу 4")
    }
}

/// Задача 5 со звёздочкой. Расширение среза — дан.
pub trait SliceExt {
    fn second_max(&self) -> Option<i64>;
}

/// Задача 5 со звёздочкой. Второй максимум.
impl SliceExt for [i64] {
    fn second_max(&self) -> Option<i64> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
