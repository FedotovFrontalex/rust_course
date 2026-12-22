//! Задачи урока 5.1. Обобщённые типы.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Два экземпляра.
///
/// Верните пару из двух экземпляров значения копируемого типа.
///
/// Пример: `twice(5)` даёт `(5, 5)`.
#[allow(unused_variables)]
pub fn twice<T: Clone>(value: T) -> (T, T) {
    // TODO: (value.clone(), value)
    todo!()
}

/// Задача 2. Большее из двух.
///
/// Верните большее из двух значений одного типа.
///
/// Пример: `max_of(3, 9)` даёт 9.
#[allow(unused_variables)]
pub fn max_of<T: PartialOrd>(first: T, second: T) -> T {
    // TODO: if first > second { first } else { second }
    todo!()
}

/// Задача 3. Тройка: три значения одного типа.
pub struct Triple<T> {
    pub first: T,
    pub second: T,
    pub third: T,
}

impl<T> Triple<T> {
    /// Создаёт тройку из трёх значений.
    pub fn new(first: T, second: T, third: T) -> Self {
        // TODO: Triple { first, second, third }
        todo!()
    }

    /// Сдвигает значения по кругу: первое становится третьим,
    /// второе — первым, третье — вторым.
    pub fn rotate(&mut self) {
        // TODO: два обмена через std::mem::swap
        todo!()
    }
}

impl Triple<i32> {
    /// Сумма трёх чисел.
    pub fn sum(&self) -> i32 {
        // TODO: self.first + self.second + self.third
        todo!()
    }
}

/// Задача 4. Первое совпадение.
///
/// Верните `Some` с индексом первого элемента, равного образцу, либо `None`.
///
/// Пример: для `[3, 1, 3]` и образца `3` результат — `Some(0)`.
#[allow(unused_variables)]
pub fn first_index<T: PartialEq>(items: &[T], target: &T) -> Option<usize> {
    // TODO: цикл по items со счётчиком индексов
    todo!()
}

/// Задача 5 со звёздочкой. Ящик с преобразованием.
pub struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    /// Создаёт ящик со значением.
    pub fn new(value: T) -> Self {
        Holder { value }
    }

    /// Достаёт значение из ящика.
    pub fn into_inner(self) -> T {
        self.value
    }

    /// Применяет к значению функцию и возвращает ящик нового типа.
    ///
    /// Пример: `Holder::new(5)` после `map(double)` содержит 10.
    #[allow(unused_variables)]
    pub fn map<U>(self, change: fn(T) -> U) -> Holder<U> {
        // TODO: Holder::new(change(self.value))
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
