//! Эталонные решения задач урока 22.6. «Конкурентность без потоков».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

/// Задача 1. Выбор фреймворка.
pub fn framework_choice(realtime_deadlines: bool, async_style: bool) -> &'static str {
    match (realtime_deadlines, async_style) {
        (true, _) => "RTIC: приоритеты прерываний",
        (false, true) => "Embassy: фьючерсы и таймеры",
        (false, false) => "RTIC: приоритеты прерываний",
    }
}

/// Задача 2. Спавн задач Embassy.
pub fn embassy_spawn(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| format!("spawner.spawn({name}()).unwrap();"))
        .collect()
}

/// Задача 3. Модель ресурсов.
pub fn resource_owner(owner: &str) -> &'static str {
    match owner {
        "rtic" => "ресурсы в app-макросе: доступ по приоритетам",
        "embassy" => "ресурсы по владению и типам",
        "std" => "мьютексы и потоки",
        _ => "модель не описана",
    }
}

/// Задача 4. Ожидание без блокировки.
pub fn async_sleep(kind: &str) -> &'static str {
    match kind {
        "embassy" => "Timer::after: фьючерс без блокировки",
        "rtic" => "delay или аппаратный таймер",
        "std" => "thread::sleep",
        _ => "не описан",
    }
}

/// Задача 5 со звёздочкой. Отчёт дедлайнов.
pub fn deadline_report(tasks: &[(&str, u32, u32)]) -> Vec<String> {
    tasks
        .iter()
        .map(|(name, work_us, deadline_us)| {
            if work_us <= deadline_us {
                format!("{name}: успевает")
            } else {
                format!("{name}: опоздание")
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
