//! Эталонные решения практических задач экзамена по Модулю 11.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::Mutex;
use std::thread;

/// Задача 1. Прогресс на атомарном счётчике.
pub struct Progress {
    done: AtomicUsize,
    total: usize,
}

impl Progress {
    /// Создаёт прогресс на `total` шагов; ничего не выполнено.
    pub fn new(total: usize) -> Self {
        Progress {
            done: AtomicUsize::new(0),
            total,
        }
    }

    /// Отмечает один выполненный шаг — не выше `total`.
    pub fn advance(&self) {
        self.done
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |done| (done < self.total).then_some(done + 1))
            .ok();
    }

    /// Доля выполненного в процентах, округлённая вниз; при нуле шагов — `0`.
    pub fn percent(&self) -> u32 {
        if self.total == 0 {
            return 0;
        }
        (self.done.load(Ordering::SeqCst) * 100 / self.total) as u32
    }
}

/// Задача 2. Канал с пределом не даёт очереди расти.
pub fn echo_bounded(texts: Vec<String>, capacity: usize) -> Vec<String> {
    let (to_worker, from_main) = mpsc::sync_channel::<String>(capacity);
    let (to_main, from_worker) = mpsc::channel::<String>();
    let count = texts.len();

    thread::spawn(move || {
        for text in from_main {
            to_main.send(text.to_uppercase()).unwrap();
        }
    });

    for text in texts {
        to_worker.send(text).unwrap();
    }
    drop(to_worker);

    from_worker.iter().take(count).collect()
}

/// Задача 3. Кэш: проверка и вставка — под одной охраной.
#[derive(Default)]
pub struct Cache {
    entries: Mutex<Vec<(String, String)>>,
}

impl Cache {
    /// Создаёт пустой кэш.
    pub fn new() -> Self {
        Cache::default()
    }

    /// `true`, если сохранённых значений нет.
    pub fn is_empty(&self) -> bool {
        self.entries.lock().unwrap().is_empty()
    }

    /// Возвращает значение по ключу; отсутствующее вычисляет через `make`
    /// и сохраняет — один раз, даже при одновременных вызовах.
    pub fn get_or_insert_with(&self, key: &str, make: impl FnOnce() -> String) -> String {
        let mut entries = self.entries.lock().unwrap();
        if let Some((_, value)) = entries.iter().find(|(stored, _)| stored == key) {
            return value.clone();
        }

        let value = make();
        entries.push((String::from(key), value.clone()));
        value
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
