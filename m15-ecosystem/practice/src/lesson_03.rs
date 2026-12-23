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

/// Пишет в общий вектор: с этой обёрткой подписчик работает как с писателем.
pub struct SharedSink(pub Arc<Mutex<Vec<u8>>>);

impl Write for SharedSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("мьютекс свободен").write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for SharedSink {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        SharedSink(Arc::clone(&self.0))
    }
}

/// Журнал, который собирает записи в памяти (задача 1).
pub struct MemoryLogger {
    /// Уровень записей, которые попадают в список.
    pub max: LevelFilter,
    /// Собранные записи вида `INFO привет`.
    pub records: Mutex<Vec<String>>,
}

impl Log for MemoryLogger {
    #[allow(unused_variables)]
    fn enabled(&self, metadata: &Metadata) -> bool {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    #[allow(unused_variables)]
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
    // TODO: решите задачу 4 — заглушка компилируется, но пишет мимо `sink` и без фильтра
    tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .finish()
}

/// Писатель, который прячет секрет (задача 5). Поля читает реализация `Write`,
/// которую вы напишете, — до решения предупреждение о неиспользуемых полях подавлено.
#[allow(dead_code)]
pub struct Redactor<W> {
    /// Писатель, которому уходят данные.
    inner: W,
    /// Что заменяется на `***`.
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
    #[allow(unused_variables)]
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
