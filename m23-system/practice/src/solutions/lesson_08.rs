//! Эталонные решения задач урока 23.8. «Диагностика».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_08`.

/// Задача 1. Инструмент по вопросу.
pub fn diag_tool(question: &str) -> &'static str {
    match question {
        "syscalls" => "strace: системные вызовы снаружи",
        "profile" => "perf: профиль процессора",
        "leaks" => "valgrind: утечки и гонки",
        "journal" => "журнал: первое место расследования",
        _ => "инструмент не подобран",
    }
}

/// Задача 2. Утечка по strace.
pub fn leak_suspected(opens: u32, closes: u32, tolerance: u32) -> bool {
    opens.saturating_sub(closes) > tolerance
}

/// Задача 3. Дескриптор под RAII.
pub fn descriptor_safe(kind: &str) -> &'static str {
    match kind {
        "raii" => "Drop закрывает: утечка невозможна",
        "manual" => "закрываю руками: жду ошибку",
        "raw" => "сырой без обёртки: утечка почти гарантирована",
        _ => "режим не описан",
    }
}

/// Задача 4. Диагностика до или после.
pub fn diag_order(step: &str) -> &'static str {
    match step {
        "journal" => "первое место: уровни и поля",
        "repro" => "минимальный тест с тем же входом",
        "profiler" => "только после воспроизведения",
        _ => "шаг не описан",
    }
}

/// Задача 5 со звёздочкой. Лимит дескрипторов.
pub fn descriptor_headroom(limit: u32, open_now: u32, per_request: u32) -> u32 {
    if per_request == 0 {
        return 0;
    }
    limit.saturating_sub(open_now) / per_request
}

#[cfg(test)]
#[path = "../lesson_08_tests.rs"]
mod tests;
