//! Итератор по значению: забирает элементы у `MiniVec` по одному.

use std::fmt;
use std::iter::FusedIterator;
use std::slice;

use crate::raw_vec::RawVec;

/// Итератор, который отдаёт элементы массива, забирая их у блока памяти.
///
/// Инвариант: элементы с индексами от `position` до `length` ещё принадлежат
/// итератору; элементы до `position` уже отданы наружу и повторно не трогаются.
#[must_use = "итераторы ленивы: без обхода они ничего не делают"]
pub struct IntoIter<T> {
    raw: RawVec<T>,
    position: usize,
    length: usize,
}

impl<T> IntoIter<T> {
    pub(crate) fn new(raw: RawVec<T>, length: usize) -> Self {
        Self {
            raw,
            position: 0,
            length,
        }
    }

    /// Элементы, которые итератор ещё не отдал.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: элементы от `position` до `length` инициализированы — инвариант итератора.
        unsafe { slice::from_raw_parts(self.raw.as_ptr().add(self.position), self.remaining()) }
    }

    fn remaining(&self) -> usize {
        self.length - self.position
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.position == self.length {
            return None;
        }

        // SAFETY: элемент с индексом `position` инициализирован. После `read` он считается
        // перемещённым: итератор не отдаст его снова и не станет уничтожать.
        let value = unsafe { self.raw.as_mut_ptr().add(self.position).read() };

        self.position += 1;

        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining(), Some(self.remaining()))
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> FusedIterator for IntoIter<T> {}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        // Неотданные элементы уничтожаются здесь ровно один раз; память освободит `RawVec`.
        while self.next().is_some() {}
    }
}

impl<T> fmt::Debug for IntoIter<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), formatter)
    }
}

// SAFETY: итератор единолично владеет блоком памяти; после переноса в другой поток
// прежний поток теряет к нему доступ.
unsafe impl<T: Send> Send for IntoIter<T> {}

// SAFETY: через общую ссылку элементы только читаются.
unsafe impl<T: Sync> Sync for IntoIter<T> {}
