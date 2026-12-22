//! Владелец памяти для `MiniVec`: выделение, рост и освобождение.
//!
//! Сам `RawVec` не знает, какие элементы инициализированы, — это ведёт `MiniVec`.

use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::mem::{size_of, swap};
use std::ptr::NonNull;

/// Блок памяти под несколько элементов `T`.
///
/// Инвариант: при положительной `capacity` указатель `pointer` ссылается на блок,
/// выделенный под раскладку `Layout::array::<T>(capacity)`; при нулевой ёмкости
/// памяти нет, а указатель — висячий.
pub(crate) struct RawVec<T> {
    pointer: NonNull<T>,
    capacity: usize,
}

impl<T> RawVec<T> {
    /// Выделяет блок под `capacity` элементов; нулевая ёмкость памяти не занимает.
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self { pointer: NonNull::dangling(), capacity: 0 };
        }

        assert!(size_of::<T>() > 0, "типы нулевого размера не поддерживаются");

        let layout = Self::layout(capacity);

        // SAFETY: размер раскладки ненулевой — ёмкость и размер элемента больше нуля.
        let block = unsafe { alloc(layout) } as *mut T;

        let pointer = match NonNull::new(block) {
            Some(pointer) => pointer,
            None => handle_alloc_error(layout),
        };

        Self { pointer, capacity }
    }

    /// Указатель на начало блока.
    pub(crate) fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }

    /// Изменяемый указатель на начало блока.
    pub(crate) fn as_mut_ptr(&mut self) -> *mut T {
        self.pointer.as_ptr()
    }

    /// Сколько элементов помещается в блок.
    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }

    /// Выделяет блок вдвое больше и переносит в него первые `length` элементов.
    pub(crate) fn grow(&mut self, length: usize) {
        let capacity = if self.capacity == 0 {
            4
        } else {
            self.capacity.checked_mul(2).expect("ёмкость переполнилась")
        };

        let mut grown = RawVec::with_capacity(capacity);

        // SAFETY: в старом блоке инициализированы `length` элементов — таков инвариант
        // `MiniVec`; новый блок выделен отдельно и вмещает их все.
        unsafe {
            grown.pointer.as_ptr().copy_from_nonoverlapping(self.pointer.as_ptr(), length);
        }

        swap(self, &mut grown);
    }

    fn layout(capacity: usize) -> Layout {
        Layout::array::<T>(capacity).expect("размер блока не помещается в адресное пространство")
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        if self.capacity == 0 {
            return;
        }

        // SAFETY: блок выделен в `with_capacity` той же раскладкой и освобождается один раз.
        unsafe { dealloc(self.pointer.as_ptr().cast(), Self::layout(self.capacity)) };
    }
}
