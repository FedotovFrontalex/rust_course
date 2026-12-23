//! Эталонные решения задач урока 15.3. «Логирование».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use log::{LevelFilter, Log, Metadata, Record};
use tracing::Subscriber;
use tracing::{debug, info, instrument, warn};
use tracing_subscriber::EnvFilter;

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
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.max
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let mut records = self.records.lock().expect("мьютекс свободен");
            records.push(format!("{} {}", record.level(), record.args()));
        }
    }

    fn flush(&self) {}
}

/// Задача 2. Списание со счёта: событие `DEBUG` до проверки, затем `WARN` или `INFO`.
pub fn withdraw(account: &str, amount: u64, balance: u64) -> Result<u64, String> {
    debug!(account, amount, "запрошено списание");
    if amount > balance {
        warn!(account, amount, balance, "недостаточно средств");
        return Err(String::from("недостаточно средств"));
    }
    info!(account, amount, "списание выполнено");
    Ok(balance - amount)
}

/// Задача 3. Читает «файл»: число символов или ошибка «пустой файл».
#[instrument(skip(contents), err)]
pub fn load(path: &str, contents: &str) -> Result<usize, String> {
    if contents.is_empty() {
        return Err(String::from("пустой файл"));
    }
    let symbols = contents.chars().count();
    info!(symbols, "файл прочитан");
    Ok(symbols)
}

/// Задача 4. Подписчик без цвета и времени: пишет в `sink` записи не выше порога `directives`.
pub fn subscriber(
    sink: Arc<Mutex<Vec<u8>>>,
    directives: &str,
) -> impl Subscriber + Send + Sync + 'static {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_writer(SharedSink(sink))
        .with_env_filter(EnvFilter::new(directives))
        .finish()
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
        let mut data = std::mem::take(&mut self.pending);
        data.extend_from_slice(buf);
        if self.secret.is_empty() {
            self.inner.write_all(&data)?;
            return Ok(buf.len());
        }
        let mut redacted = Vec::with_capacity(data.len());
        let mut position = 0;
        while position < data.len() {
            if data[position..].starts_with(&self.secret) {
                redacted.extend_from_slice(b"***");
                position += self.secret.len();
            } else {
                redacted.push(data[position]);
                position += 1;
            }
        }
        let mut keep = 0;
        for length in 1..self.secret.len() {
            if redacted.ends_with(&self.secret[..length]) {
                keep = length;
            }
        }
        self.pending = redacted.split_off(redacted.len() - keep);
        self.inner.write_all(&redacted)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let tail = std::mem::take(&mut self.pending);
        self.inner.write_all(&tail)?;
        self.inner.flush()
    }
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
