//! Эталонные решения задач урока 11.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

/// Задача 1. Счётчик без блокировки: важен только итог.
#[derive(Default)]
pub struct Hits {
    count: AtomicUsize,
}

impl Hits {
    /// Создаёт счётчик с нулём.
    pub fn new() -> Self {
        Hits::default()
    }

    /// Увеличивает значение на `amount`.
    pub fn add(&self, amount: usize) {
        self.count.fetch_add(amount, Ordering::Relaxed);
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> usize {
        self.count.load(Ordering::Relaxed)
    }
}

/// Задача 2. `update` применяет функцию к текущему значению атомарно.
pub struct Limited {
    value: AtomicUsize,
    cap: usize,
}

impl Limited {
    /// Создаёт счётчик с нулевым значением и пределом `cap`.
    pub fn new(cap: usize) -> Self {
        Limited {
            value: AtomicUsize::new(0),
            cap,
        }
    }

    /// Прибавляет единицу не выше предела и возвращает новое значение.
    pub fn increase(&self) -> usize {
        let previous = self
            .value
            .update(Ordering::SeqCst, Ordering::SeqCst, |value| (value + 1).min(self.cap));
        (previous + 1).min(self.cap)
    }

    /// Возвращает текущее значение.
    pub fn get(&self) -> usize {
        self.value.load(Ordering::SeqCst)
    }
}

/// Задача 3. Замена `false` на `true` удаётся ровно одному потоку.
#[derive(Default)]
pub struct Latch {
    taken: AtomicBool,
}

impl Latch {
    /// Создаёт незащёлкнутую защёлку.
    pub fn new() -> Self {
        Latch::default()
    }

    /// Возвращает `true` первому вызвавшему, остальным — `false`.
    pub fn trip(&self) -> bool {
        self.taken
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }
}

/// Задача 4. Флаг — единственное, что сообщается через переменную: хватает `Relaxed`.
pub fn run_until_stopped(stop: &AtomicBool, tick: Duration) -> usize {
    let mut ticks = 0;
    while !stop.load(Ordering::Relaxed) {
        thread::sleep(tick);
        ticks += 1;
    }
    ticks
}

/// Задача 4. Спит и поднимает флаг.
pub fn stop_after(stop: &AtomicBool, after: Duration) {
    thread::sleep(after);
    stop.store(true, Ordering::Relaxed);
}

/// Задача 5 со звёздочкой. Слот занимается, только если свободные есть.
pub struct Slots {
    free: AtomicUsize,
}

impl Slots {
    /// Создаёт ресурс на `capacity` пользователей.
    pub fn new(capacity: usize) -> Self {
        Slots {
            free: AtomicUsize::new(capacity),
        }
    }

    /// Занимает слот; `false`, если свободных нет.
    pub fn acquire(&self) -> bool {
        self.free
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |free| free.checked_sub(1))
            .is_ok()
    }

    /// Возвращает слот.
    pub fn release(&self) {
        self.free.fetch_add(1, Ordering::SeqCst);
    }

    /// Число свободных слотов.
    pub fn available(&self) -> usize {
        self.free.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
