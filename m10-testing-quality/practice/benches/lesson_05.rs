//! Бенчмарки к задачам урока 10.5: эталон и быстрая версия на одних данных.
//!
//! Запуск из папки `practice`: `cargo bench`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use m10_practice::lesson_05::{
    count_substrings, fibonacci, fibonacci_recursive, indent, sum_squares, sum_squares_loop,
    word_frequencies, word_frequencies_naive,
};

fn squares(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_squares");
    for n in [100_u64, 10_000, 1_000_000] {
        group.bench_with_input(BenchmarkId::new("loop", n), &n, |b, &n| {
            b.iter(|| sum_squares_loop(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("formula", n), &n, |b, &n| {
            b.iter(|| sum_squares(black_box(n)))
        });
    }
    group.finish();
}

fn fibonacci_numbers(c: &mut Criterion) {
    let mut group = c.benchmark_group("fibonacci");
    group.bench_function("recursive/20", |b| {
        b.iter(|| fibonacci_recursive(black_box(20)))
    });
    group.bench_function("iterative/90", |b| b.iter(|| fibonacci(black_box(90))));
    group.finish();
}

fn frequencies(c: &mut Criterion) {
    let text = "кот пёс бык кот ".repeat(200);
    let mut group = c.benchmark_group("word_frequencies");
    group.bench_function("naive/800", |b| {
        b.iter(|| word_frequencies_naive(black_box(&text)))
    });
    group.bench_function("entry/800", |b| {
        b.iter(|| word_frequencies(black_box(&text)))
    });
    group.finish();
}

fn indentation(c: &mut Criterion) {
    let lines: Vec<String> = (0..1000).map(|number| format!("строка номер {number}")).collect();
    c.bench_function("indent 1000 lines", |b| {
        b.iter(|| indent(black_box(&lines), 4))
    });
}

fn substrings(c: &mut Criterion) {
    let haystack = "абракадабра".repeat(500);
    c.bench_function("count_substrings 5500 chars", |b| {
        b.iter(|| count_substrings(black_box(&haystack), black_box("бра")))
    });
}

criterion_group!(
    benches,
    squares,
    fibonacci_numbers,
    frequencies,
    indentation,
    substrings
);
criterion_main!(benches);
