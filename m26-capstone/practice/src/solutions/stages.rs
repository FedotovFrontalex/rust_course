//! Эталонные решения этапных задач диплома.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions`.

// --- Урок 26.1. Проектирование ---

/// Задача 1. План проектирования.
pub fn design_stage() -> Vec<&'static str> {
    vec![
        "тема и мотивация",
        "требования: входы, выходы, ограничения",
        "архитектура: крейты и границы",
        "план работ: этапы и сроки",
    ]
}

/// Задача 2. Тема по критериям.
pub fn topic_fits(size_weeks: u32, has_demo: bool, uses_course: bool) -> &'static str {
    if !(4..=16).contains(&size_weeks) {
        "пересмотрите объём"
    } else if !has_demo {
        "нужна демонстрация"
    } else if !uses_course {
        "подключите модули курса"
    } else {
        "подходит"
    }
}

/// Задача 3. Требование одной строкой.
pub fn requirement_line(input: &str, output: &str, constraint: &str) -> String {
    format!("вход: {input}; выход: {output}; ограничение: {constraint}")
}

/// Задача 4. Имя ADR.
pub fn adr_title(number: u32, title: &str) -> String {
    format!("ADR-{number:04}: {title}")
}

/// Задача 5 со звёздочкой. Оценка этапа с запасом.
pub fn stage_estimate(days_optimistic: u32) -> u32 {
    days_optimistic * 2
}

// --- Урок 26.2. Разработка ---

/// Задача 1. План разработки.
pub fn development_stage() -> Vec<&'static str> {
    vec![
        "каркас крейта и CI",
        "логика с тестами",
        "интеграция с ОС или сервисом",
        "регулярные разборы кода",
    ]
}

/// Задача 2. Порядок этапов.
pub fn stage_order(stage: u32) -> &'static str {
    match stage {
        1 => "логика: домен с тестами",
        2 => "интеграция: адаптеры к ОС",
        3 => "интерфейс: CLI/GUI",
        _ => "этап не описан",
    }
}

/// Задача 3. Этап завершён?
pub fn stage_complete(tests_ok: bool, ci_ok: bool, has_commit: bool) -> bool {
    tests_ok && ci_ok && has_commit
}

/// Задача 4. Вопросы разбора.
pub fn review_points(arch_drift: bool, adr_stale: bool, on_schedule: bool) -> Vec<String> {
    let mut points = Vec::new();
    if arch_drift {
        points.push("архитектура дрейфует".to_string());
    }
    if adr_stale {
        points.push("ADR устарели".to_string());
    }
    if !on_schedule {
        points.push("этап отстаёт".to_string());
    }
    points
}

/// Задача 5 со звёздочкой. Отставание плана.
pub fn plan_delta(planned: u32, done: u32) -> String {
    if done >= planned {
        String::from("по плану")
    } else {
        format!("отставание {}%", (planned - done) * 100 / planned)
    }
}

// --- Урок 26.3. Выпуск ---

/// Задача 1. План выпуска.
pub fn release_stage() -> Vec<&'static str> {
    vec![
        "тесты зелёные",
        "документация README и rustdoc",
        "CI: fmt, clippy, test на матрице",
        "публикация или деплой",
    ]
}

/// Задача 2. Гейт релиза.
pub fn release_gate(tests: bool, clippy: bool, docs: bool, metadata: bool) -> Vec<String> {
    let mut problems = Vec::new();
    if !tests {
        problems.push("тесты".to_string());
    }
    if !clippy {
        problems.push("clippy".to_string());
    }
    if !docs {
        problems.push("документация".to_string());
    }
    if !metadata {
        problems.push("метаданные".to_string());
    }
    if problems.is_empty() {
        vec!["гейт пройден".to_string()]
    } else {
        problems
    }
}

/// Задача 3. Пункт README.
pub fn readme_ok(has_title: bool, has_usage: bool, has_example: bool) -> bool {
    has_title && has_usage && has_example
}

/// Задача 4. Артефакт релиза.
pub fn release_artifact(kind: &str) -> &'static str {
    match kind {
        "library" => "crates.io",
        "cli" => "инсталляторы матрицей",
        "service" => "контейнер",
        _ => "тип не описан",
    }
}

/// Задача 5 со звёздочкой. Тег версии.
pub fn version_tag(prefix: &str, version: &str) -> String {
    format!("{prefix}{version}")
}

// --- Урок 26.4. Защита ---

/// Задача 1. План защиты.
pub fn defense_stage() -> Vec<&'static str> {
    vec![
        "демонстрация работы",
        "архитектура и решения",
        "слабые места и планы роста",
        "ответы на вопросы",
    ]
}

/// Задача 2. Ответ с опорой.
pub fn defense_answer(question: &str, support: &str) -> String {
    format!("{question}: см. {support}")
}

/// Задача 3. Честность слабых мест.
pub fn weakness_honest(known: bool, documented: bool) -> &'static str {
    match (known, documented) {
        (true, true) => "честно: описано в ADR",
        (true, false) => "скрыто: хуже для защиты",
        _ => "не найдено: проверьте ещё",
    }
}

/// Задача 4. План роста.
pub fn growth_plan(step: u32) -> &'static str {
    match step {
        1 => "новые платформы",
        2 => "оптимизации по профилю",
        3 => "v2 с новыми фичами",
        _ => "шаг не описан",
    }
}

/// Задача 5 со звёздочкой. Проверка демонстрации.
pub fn demo_ready(
    scenario_rehearsed: bool,
    data_prepared: bool,
    time_5_10_min: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    if !scenario_rehearsed {
        problems.push("сценарий не отрепетирован".to_string());
    }
    if !data_prepared {
        problems.push("данные не подготовлены".to_string());
    }
    if !time_5_10_min {
        problems.push("вне 5–10 минут".to_string());
    }
    if problems.is_empty() {
        vec!["демонстрация готова".to_string()]
    } else {
        problems
    }
}

#[cfg(test)]
#[path = "../stages_tests.rs"]
mod tests;
