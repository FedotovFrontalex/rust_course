//! Тесты к задачам урока 15.3. «Логирование».

use std::io::Write;
use std::sync::{Arc, Mutex};

use log::{Level, LevelFilter, Log, Metadata, Record};
use tracing::Subscriber;
use tracing::{debug, info};
use tracing_subscriber::EnvFilter;

use super::*;

fn capture(directives: &str) -> (Arc<Mutex<Vec<u8>>>, impl Subscriber + Send + Sync + 'static) {
    let sink = Arc::new(Mutex::new(Vec::new()));
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_writer(SharedSink(sink.clone()))
        .with_env_filter(EnvFilter::new(directives))
        .finish();
    (sink, subscriber)
}

fn text(sink: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8(sink.lock().expect("мьютекс свободен").clone())
        .expect("это UTF-8")
}

#[test]
fn memory_logger_keeps_records_at_or_above_the_limit() {
    let logger = MemoryLogger {
        max: LevelFilter::Info,
        records: Mutex::new(Vec::new()),
    };
    logger.log(&Record::builder().args(format_args!("привет")).level(Level::Info).build());

    let records = logger.records.lock().expect("мьютекс свободен");
    assert_eq!(*records, ["INFO привет"]);
}

#[test]
fn memory_logger_skips_records_below_the_limit() {
    let logger = MemoryLogger {
        max: LevelFilter::Info,
        records: Mutex::new(Vec::new()),
    };
    logger.log(&Record::builder().args(format_args!("подробность")).level(Level::Debug).build());

    assert!(logger.records.lock().expect("мьютекс свободен").is_empty());
}

#[test]
fn memory_logger_answers_enabled() {
    let logger = MemoryLogger {
        max: LevelFilter::Info,
        records: Mutex::new(Vec::new()),
    };

    assert!(!logger.enabled(&Metadata::builder().level(Level::Debug).build()));
    assert!(logger.enabled(&Metadata::builder().level(Level::Error).build()));
}

#[test]
fn withdraw_reports_a_successful_transfer() {
    let (sink, subscriber) = capture("info");

    let left = tracing::subscriber::with_default(subscriber, || withdraw("Анна", 100, 500))
        .expect("средств хватает");

    assert_eq!(left, 400);
    let log = text(&sink);
    let expected = r#"списание выполнено account="Анна" amount=100"#;
    assert!(log.contains(expected), "{log}");
}

#[test]
fn withdraw_warns_about_insufficient_funds() {
    let (sink, subscriber) = capture("info");

    let result = tracing::subscriber::with_default(subscriber, || withdraw("Анна", 600, 500));
    assert_eq!(result, Err(String::from("недостаточно средств")));

    let log = text(&sink);
    let expected = r#"account="Анна" amount=600 balance=500"#;
    assert!(log.contains("WARN"), "{log}");
    assert!(log.contains(expected), "{log}");
}

#[test]
fn load_counts_symbols_inside_a_span() {
    let (sink, subscriber) = capture("info");

    let symbols = tracing::subscriber::with_default(subscriber, || load("a.txt", "привет"))
        .expect("файл не пуст");

    assert_eq!(symbols, 6);
    let log = text(&sink);
    let expected = r#"load{path="a.txt"}: файл прочитан symbols=6"#;
    assert!(log.contains(expected), "{log}");
}

#[test]
fn load_reports_an_empty_file_as_an_error() {
    let (sink, subscriber) = capture("info");

    let result = tracing::subscriber::with_default(subscriber, || load("a.txt", ""));
    assert_eq!(result, Err(String::from("пустой файл")));

    let log = text(&sink);
    assert!(log.contains("ERROR"), "{log}");
    assert!(log.contains("пустой файл"), "{log}");
}

#[test]
fn subscriber_honours_the_directives() {
    let sink = Arc::new(Mutex::new(Vec::new()));

    tracing::subscriber::with_default(subscriber(sink.clone(), "info"), || {
        info!("важно");
        debug!("подробность");
    });

    let log = text(&sink);
    assert!(log.contains("важно"), "{log}");
    assert!(!log.contains("подробность"), "{log}");
}

#[test]
fn subscriber_writes_plain_lines_without_timestamps() {
    let sink = Arc::new(Mutex::new(Vec::new()));

    tracing::subscriber::with_default(subscriber(sink.clone(), "info"), || info!("важно"));

    let log = text(&sink);
    assert!(!log.contains('\x1b'), "{log:?}");
    assert!(!log.starts_with(char::is_numeric), "{log:?}");
}

#[test]
fn redactor_hides_the_secret() {
    let mut sink = Vec::new();
    let mut writer = Redactor::new(&mut sink, "пароль");

    writer.write_all("вход: пароль принят".as_bytes()).expect("пишется");
    writer.flush().expect("сбрасывается");

    assert_eq!(sink, "вход: *** принят".as_bytes());
}

#[test]
fn redactor_hides_a_secret_split_across_writes() {
    let mut sink = Vec::new();
    let mut writer = Redactor::new(&mut sink, "пароль");

    writer.write_all("вход: пар".as_bytes()).expect("пишется");
    writer.write_all("оль принят".as_bytes()).expect("пишется");
    writer.flush().expect("сбрасывается");

    assert_eq!(sink, "вход: *** принят".as_bytes());
}

#[test]
fn redactor_hides_every_occurrence() {
    let mut sink = Vec::new();
    let mut writer = Redactor::new(&mut sink, "12");

    writer.write_all(b"a12b12c").expect("пишется");

    assert_eq!(sink, b"a***b***c");
}

#[test]
fn redactor_releases_the_tail_on_flush() {
    let mut sink = Vec::new();
    let mut writer = Redactor::new(&mut sink, "секрет");

    writer.write_all("это секре".as_bytes()).expect("пишется");
    writer.flush().expect("сбрасывается");

    assert_eq!(sink, "это секре".as_bytes());
}

#[test]
fn redactor_ignores_an_empty_secret() {
    let mut sink = Vec::new();
    let mut writer = Redactor::new(&mut sink, "");

    writer.write_all("пароль".as_bytes()).expect("пишется");

    assert_eq!(sink, "пароль".as_bytes());
}
