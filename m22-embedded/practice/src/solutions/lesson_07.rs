//! Эталонные решения задач урока 22.7. «Память».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

/// Задача 1. Коллекции heapless.
pub fn heapless_cap(kind: &str) -> &'static str {
    match kind {
        "Vec" => "Vec<T, N>: ёмкость N на компиляции",
        "String" => "String<N>: буфер фиксированной длины",
        "Deque" => "кольцевой буфер",
        "IndexMap" => "словарь без аллокатора",
        _ => "коллекция не описана",
    }
}

/// Задача 2. Влезает ли в статику.
pub fn fits_in_static(size_bytes: usize, static_budget: usize) -> bool {
    size_bytes <= static_budget
}

/// Задача 3. Цена аллокаций.
pub fn alloc_cost(n_allocs: u32, per_alloc_us: u32) -> u32 {
    n_allocs * per_alloc_us
}

/// Задача 4. Поведение при переполнении.
pub fn overflow_behavior(kind: &str) -> &'static str {
    match kind {
        "plain" => "стек портит соседние данные молча",
        "flip" => "flip-link: переполнение — жёсткий отказ",
        "heapless" => "коллекция возвращает Err: отказ как значение",
        _ => "не описано",
    }
}

/// Задача 5 со звёздочкой. Бюджет RAM.
pub fn ram_budget(globals: &[(&str, usize)]) -> usize {
    globals.iter().map(|(name, size)| *size).sum()
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
