use criterion::{criterion_group, criterion_main, Criterion};
use parser_opt::{parse_optimized, parse_original};

fn bench_parse(c: &mut Criterion) {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();
    c.bench_function("исходный 10000", |b| {
        b.iter(|| parse_original(&text))
    });
    c.bench_function("оптимизированный 10000", |b| {
        b.iter(|| parse_optimized(&text))
    });
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
