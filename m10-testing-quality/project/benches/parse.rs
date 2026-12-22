//! Бенчмарки библиотеки `settings`: разбор на входах разного размера,
//! запись в текст и чтение одного параметра.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use settings::Settings;
use std::hint::black_box;

/// Документ из `sections` секций с разными именами.
fn document(sections: usize) -> String {
    let mut text = String::new();
    for index in 0..sections {
        text.push_str(&format!(
            "[section{index}]\nport = 8080\nhost = localhost\n\n"
        ));
    }
    text
}

fn parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse by sections");
    for sections in [10, 100, 1000] {
        let text = document(sections);
        group.throughput(Throughput::Bytes(text.len() as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(sections),
            &text,
            |b, text| b.iter(|| Settings::parse(black_box(text))),
        );
    }
    group.finish();

    c.bench_function("to_text 100 sections", |b| {
        let settings = Settings::parse(&document(100)).expect("документ корректен");
        b.iter(|| black_box(&settings).to_text())
    });

    c.bench_function("get server.port", |b| {
        let settings = Settings::parse("[server]\nport = 8080\n").expect("документ корректен");
        b.iter(|| black_box(&settings).get::<i64>("server.port"))
    });
}

criterion_group!(benches, parsing);
criterion_main!(benches);
