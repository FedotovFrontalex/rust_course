//! Сравнение исходной и оптимизированной версий.

use parser_opt::{parse_optimized, parse_original};

fn main() {
    let text: String = (0..10000)
        .map(|i| format!("key_{i} = value_{i}
"))
        .collect();

    let start = std::time::Instant::now();
    let original = parse_original(&text).expect("парсинг");
    let original_time = start.elapsed();

    let start = std::time::Instant::now();
    let optimized = parse_optimized(&text).expect("парсинг");
    let optimized_time = start.elapsed();

    println!("строк: {}", original.len());
    println!("исходный: {original_time:?}");
    println!("оптимизированный: {optimized_time:?}");
    println!("результаты совпадают: {}", original == optimized);
}
