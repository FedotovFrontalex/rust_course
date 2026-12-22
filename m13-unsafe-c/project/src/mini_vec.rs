//! Динамический массив `MiniVec`: элементы, инвариант и методы.

use std::fmt;
use std::mem::replace;
use std::ops::{Deref, DerefMut};
use std::slice;

use crate::iter::IntoIter;
use crate::raw_vec::RawVec;

/// Динамический массив, который сам владеет памятью под элементы.
///
/// Инвариант: в блоке `raw` инициализированы ровно первые `length` элементов,
/// и `length` не превышает ёмкости блока. Каждый метод обязан сохранить его.
///
/// Типы нулевого размера не поддерживаются.
pub struct MiniVec<T> {
    raw: RawVec<T>,
    length: usize,
}

impl<T> MiniVec<T> {
    /// Пустой массив без выделенной памяти.
    pub fn new() -> Self {
        Self {
            raw: RawVec::with_capacity(0),
            length: 0,
        }
    }

    /// Пустой массив с запасом памяти под `capacity` элементов.
    ///
    /// # Panics
    ///
    /// Паникует, если `T` — тип нулевого размера и `capacity` больше нуля.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            raw: RawVec::with_capacity(capacity),
            length: 0,
        }
    }

    /// Сколько элементов в массиве.
    pub fn len(&self) -> usize {
        self.length
    }

    /// Пуст ли массив.
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Сколько элементов помещается без роста.
    pub fn capacity(&self) -> usize {
        self.raw.capacity()
    }

    /// Добавляет элемент в конец, при необходимости увеличивая блок.
    ///
    /// # Panics
    ///
    /// Паникует, если `T` — тип нулевого размера и массив заполнился.
    pub fn push(&mut self, value: T) {
        if self.length == self.raw.capacity() {
            self.raw.grow(self.length);
        }

        // SAFETY: после возможного роста `length` меньше ёмкости. Слот за последним
        // элементом не инициализирован, поэтому запись через `write` не вызовет
        // чужой `Drop`.
        unsafe { self.raw.as_mut_ptr().add(self.length).write(value) };

        self.length += 1;
    }

    /// Удаляет и возвращает последний элемент.
    pub fn pop(&mut self) -> Option<T> {
        if self.length == 0 {
            return None;
        }

        self.length -= 1;

        // SAFETY: элемент с индексом `length` был добавлен раньше и ещё не считывался.
        // После `read` он считается перемещённым и при уничтожении массива пропускается.
        Some(unsafe { self.raw.as_mut_ptr().add(self.length).read() })
    }

    /// Удаляет все элементы.
    pub fn clear(&mut self) {
        while self.pop().is_some() {}
    }

    /// Оставляет первые `length` элементов.
    pub fn truncate(&mut self, length: usize) {
        while self.length > length {
            self.pop();
        }
    }

    /// Вставляет элемент по индексу, сдвигая хвост вправо.
    ///
    /// # Panics
    ///
    /// Паникует, если `index` больше длины массива.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.length, "индекс {index} вне массива длины {}", self.length);

        if self.length == self.raw.capacity() {
            self.raw.grow(self.length);
        }

        // SAFETY: после роста `length` меньше ёмкости, поэтому индекс `length + 1`
        // не выходит за границу блока; `copy_from` допускает перекрытие областей.
        unsafe {
            let pointer = self.raw.as_mut_ptr();

            pointer.add(index + 1).copy_from(pointer.add(index), self.length - index);
            pointer.add(index).write(value);
        }

        self.length += 1;
    }

    /// Удаляет и возвращает элемент по индексу, сдвигая хвост влево.
    ///
    /// # Panics
    ///
    /// Паникует, если `index` не меньше длины массива.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.length, "индекс {index} вне массива длины {}", self.length);

        self.length -= 1;

        // SAFETY: `index` меньше старой длины, поэтому элемент инициализирован.
        // После `read` он считается перемещённым; хвост сдвигается на его место.
        unsafe {
            let pointer = self.raw.as_mut_ptr();
            let value = pointer.add(index).read();

            pointer.add(index).copy_from(pointer.add(index + 1), self.length - index);

            value
        }
    }

    /// Элементы как срез только для чтения.
    pub fn as_slice(&self) -> &[T] {
        self
    }

    /// Элементы как изменяемый срез.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self
    }
}

impl<T> Deref for MiniVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: первые `length` элементов инициализированы — инвариант типа.
        unsafe { slice::from_raw_parts(self.raw.as_ptr(), self.length) }
    }
}

impl<T> DerefMut for MiniVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: как в `Deref`; `&mut self` даёт право менять элементы.
        unsafe { slice::from_raw_parts_mut(self.raw.as_mut_ptr(), self.length) }
    }
}

impl<T> Drop for MiniVec<T> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<T: Clone> Clone for MiniVec<T> {
    fn clone(&self) -> Self {
        let mut copy = MiniVec::with_capacity(self.length);

        for value in self.iter() {
            copy.push(value.clone());
        }

        copy
    }
}

impl<T> Default for MiniVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: fmt::Debug> fmt::Debug for MiniVec<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), formatter)
    }
}

impl<T> FromIterator<T> for MiniVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = MiniVec::new();

        for value in iter {
            vec.push(value);
        }

        vec
    }
}

impl<T> IntoIterator for MiniVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        let mut vec = self;

        // Блок переходит итератору; массив остаётся пустым, и его `Drop` ничего не делает.
        let raw = replace(&mut vec.raw, RawVec::with_capacity(0));
        let length = replace(&mut vec.length, 0);

        IntoIter::new(raw, length)
    }
}

// SAFETY: массив единолично владеет блоком памяти; после переноса в другой поток
// прежний поток теряет к нему доступ.
unsafe impl<T: Send> Send for MiniVec<T> {}

// SAFETY: через общую ссылку элементы только читаются; менять их может только `&mut`.
unsafe impl<T: Sync> Sync for MiniVec<T> {}
