//! Эталонные решения задач урока 23.5. «Процессы и сигналы».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Назначение сигнала.
pub fn signal_meaning(signal: &str) -> &'static str {
    match signal {
        "SIGTERM" => "прошба завершиться: docker stop",
        "SIGINT" => "Ctrl+C",
        "SIGHUP" => "терминал закрылся",
        "SIGKILL" => "нельзя перехватить: мгновенное убийство",
        _ => "сигнал не описан",
    }
}

/// Задача 2. Канал конвейера.
pub fn pipeline_connections(stages: usize) -> usize {
    stages.saturating_sub(1)
}

/// Задача 3. Знак дренажа.
pub fn drain_line(signal: &str, saved: bool) -> String {
    let status = if saved { "ок" } else { "не выполнен" };
    format!("сигнал {signal}: дренаж {status}")
}

/// Задача 4. Код выхода.
pub fn exit_code(success: bool, drained: bool) -> i32 {
    match (success, drained) {
        (false, _) => 2,
        (true, true) => 0,
        (true, false) => 1,
    }
}

/// Задача 5 со звёздочкой. Многократный Ctrl+C.
pub fn ctrl_c_protocol(signals: &[&str], drain_done: bool) -> u32 {
    let mut counted = 0;
    for signal in signals {
        match *signal {
            "SIGTERM" => break,
            "SIGINT" if !drain_done => counted += 1,
            _ => {}
        }
    }
    counted
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
