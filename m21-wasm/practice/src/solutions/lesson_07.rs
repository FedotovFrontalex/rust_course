//! Эталонные решения задач урока 21.7. «Отладка, тестирование, размер».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Эффект хука паники.
pub fn panic_hook_effect(kind: &str) -> &'static str {
    match kind {
        "with" => "паника: сообщение и стек в console.error",
        "without" => "паника: короткое сообщение без кадров",
        _ => "режим не описан",
    }
}

/// Задача 2. Раннер тестов.
pub fn test_runner(goal: &str) -> &'static str {
    match goal {
        "headless" => "wasm-pack test --headless --chrome",
        "node" => "wasm-pack test --node",
        "plain" => "cargo test",
        _ => "неизвестный раннер",
    }
}

/// Задача 3. Вердикт бюджета.
pub fn size_verdict(total_kb: u32, limit_kb: u32) -> String {
    if total_kb <= limit_kb {
        format!("в лимите: {total_kb} КБ")
    } else {
        format!("превышение: {} КБ", total_kb - limit_kb)
    }
}

/// Задача 4. Отчёт размера.
pub fn size_report(items: &[(&str, u32)]) -> Vec<String> {
    let mut sorted: Vec<(&str, u32)> = items.to_vec();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    sorted
        .iter()
        .map(|(name, kb)| format!("{name}: {kb} КБ"))
        .collect()
}

/// Задача 5 со звёздочкой. Кадры с source maps.
pub fn mapped_frames(frames: &[&str]) -> usize {
    frames.iter().filter(|frame| frame.contains(".rs:")).count()
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
