//! Задачи урока 13.3. Небезопасные функции и типажи.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Задача 1. Меняет местами значения по двум адресам.
///
/// # Safety
///
/// Оба указателя валидны для чтения и записи и указывают на разные значения.
#[allow(unused_variables)]
pub unsafe fn swap_unchecked<T>(a: *mut T, b: *mut T) {
    // TODO: решите задачу 1
    todo!()
}

/// Возвращает последний элемент среза — для задачи 2.
///
/// # Safety
///
/// Срез не должен быть пустым.
pub unsafe fn last_unchecked(values: &[u32]) -> u32 {
    // SAFETY: непустоту гарантирует вызывающий, индекс `len - 1` внутри среза.
    unsafe { *values.as_ptr().add(values.len() - 1) }
}

/// Задача 2. Безопасная обёртка над `last_unchecked`.
#[allow(unused_variables)]
pub fn last(values: &[u32]) -> Option<u32> {
    // TODO: решите задачу 2
    todo!()
}

/// Задачи 3 и 5. Значение, которое можно разобрать на байты и собрать обратно.
///
/// # Safety
///
/// `from_bytes` обязана вернуть корректное значение для любого набора байтов,
/// а `to_bytes` — байты, из которых `from_bytes` даёт то же значение.
pub unsafe trait ByteView: Sized {
    /// Собирает значение из четырёх байтов.
    ///
    /// # Safety
    ///
    /// Любые четыре байта допустимы: реализация отвечает за корректность результата.
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self;

    /// Разбирает значение в байты.
    ///
    /// # Safety
    ///
    /// Возвращает байты, из которых `from_bytes` даёт то же значение.
    unsafe fn to_bytes(&self) -> [u8; 4];
}

/// Задача 3. Отношение, сохранённое как 32-битное число.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio(pub u32);

unsafe impl ByteView for Ratio {
    #[allow(unused_variables)]
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    unsafe fn to_bytes(&self) -> [u8; 4] {
        // TODO: решите задачу 3
        todo!()
    }
}

/// Задача 4. Единственный владелец значения в куче.
pub struct Owner {
    value: *mut u32,
}

impl Owner {
    /// Размещает значение в куче.
    pub fn new(value: u32) -> Self {
        Self { value: Box::into_raw(Box::new(value)) }
    }

    /// Читает значение.
    pub fn get(&self) -> u32 {
        // SAFETY: `value` получен из `Box::into_raw` в `new` и живёт, пока жив `Owner`.
        unsafe { *self.value }
    }
}

// TODO: решите задачу 4 — разрешите передачу `Owner` в другой поток

impl Drop for Owner {
    fn drop(&mut self) {
        // TODO: решите задачу 4 — освободите значение
        todo!()
    }
}

/// Задача 5 со звёздочкой. Флаг: корректны только значения 0 и 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    Off,
    On,
}

unsafe impl ByteView for Flag {
    #[allow(unused_variables)]
    unsafe fn from_bytes(bytes: [u8; 4]) -> Self {
        // TODO: решите задачу 5
        todo!()
    }

    unsafe fn to_bytes(&self) -> [u8; 4] {
        // TODO: решите задачу 5
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
