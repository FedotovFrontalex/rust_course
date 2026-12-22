//! Задачи урока 15.3. «Логирование».
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.
//!
//! Реализуйте типаж `Log` для `MemoryLogger`, напишите функции с событиями
//! и соберите подписчика для тестов. Задача 5 — со звёздочкой.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use log::{LevelFilter, Log, Metadata, Record};
use tracing::Subscriber;

/// Журнал, который собирает записи в памяти (задача 1).
pub struct MemoryLogger {
    /// Уровень записей, которые попадают в список.
    pub max: LevelFilter,
    /// Собранные записи вида `INFO привет`.
    pub records: Mutex<Vec<String>>,
}

impl Log for MemoryLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    fn log(&self, record: &Record) {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    fn flush(&self) {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }
}

/// Задача 2. Списание со счёта: событие `DEBUG` до проверки, затем `WARN` или `INFO`.
#[allow(unused_variables)]
pub fn withdraw(account: &str, amount: u64, balance: u64) -> Result<u64, String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Читает «файл»: число символов или ошибка «пустой файл».
#[allow(unused_variables)]
pub fn load(path: &str, contents: &str) -> Result<usize, String> {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Подписчик без цвета и времени: пишет в `sink` записи не выше порога `directives`.
#[allow(unused_variables)]
pub fn subscriber(
    sink: Arc<Mutex<Vec<u8>>>,
    directives: &str,
) -> impl Subscriber + Send + Sync + 'static {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Писатель, который прячет секрет (задача 5).
pub struct Redactor<W> {
    inner: W,
    secret: Vec<u8>,
    /// Хвост, в котором может начинаться секрет.
    pending: Vec<u8>,
}

impl<W: Write> Redactor<W> {
    /// Создаёт писателя над `inner`; вхождения `secret` заменяются на `***`.
    pub fn new(inner: W, secret: &str) -> Self {
        Redactor {
            inner,
            secret: secret.as_bytes().to_vec(),
            pending: Vec::new(),
        }
    }
}

/// Задача 5 со звёздочкой. Пишет в `inner`, заменяя каждое вхождение секрета на `***`.
impl<W: Write> Write for Redactor<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }

    fn flush(&mut self) -> io::Result<()> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
