//! Эталонные решения задач урока 21.6. «Фреймворки».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Модель реактивности.
pub fn reactivity_scope(kind: &str) -> &'static str {
    match kind {
        "fine" => "перерисовываются только зависимые узлы",
        "vdom" => "перерисовывается дерево и сравнивается с прошлым",
        _ => "модель не описана",
    }
}

/// Задача 2. Узлы виртуального дерева.
pub fn vdom_nodes(width: u32, depth: u32) -> u64 {
    let mut total = 0u64;
    let mut level = 1u64;
    for _ in 0..=depth {
        total += level;
        level *= width as u64;
    }
    total
}

/// Задача 3. Стоимость разницы.
pub fn diff_cost(old: &[u32], new: &[u32]) -> usize {
    let mismatched = old
        .iter()
        .zip(new)
        .filter(|(first, second)| first != second)
        .count();
    mismatched + old.len().abs_diff(new.len())
}

/// Задача 4. Платформы фреймворка.
pub fn target_of(framework: &str) -> &'static str {
    match framework {
        "leptos" => "веб и SSR",
        "yew" => "веб",
        "dioxus" => "веб, десктоп и мобильные",
        _ => "неизвестный фреймворк",
    }
}

/// Задача 5 со звёздочкой. Обновления сигнала.
pub fn signal_updates(values: &[u32]) -> u32 {
    if values.is_empty() {
        return 0;
    }
    values
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count() as u32
        + 1
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
