//! Этапные задачи диплома: чек-листы и артефакты этапов.
//!
//! Задачи всех четырёх уроков модуля — в этом файле, тесты к ним —
//! в `stages_tests.rs`. Проверка из папки `practice`: `cargo test`.
//!
//! Диплом — собственный проект студента, поэтому задачи — каркас этапов:
//! планирование, разработка, выпуск, защита.

// --- Урок 26.1. Проектирование ---

/// Задача 1. План проектирования.
pub fn design_stage() -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Тема по критериям.
#[allow(unused_variables)]
pub fn topic_fits(size_weeks: u32, has_demo: bool, uses_course: bool) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Требование одной строкой.
#[allow(unused_variables)]
pub fn requirement_line(input: &str, output: &str, constraint: &str) -> String {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Имя ADR.
#[allow(unused_variables)]
pub fn adr_title(number: u32, title: &str) -> String {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Оценка этапа с запасом.
#[allow(unused_variables)]
pub fn stage_estimate(days_optimistic: u32) -> u32 {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

// --- Урок 26.2. Разработка ---

/// Задача 1. План разработки.
pub fn development_stage() -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Порядок этапов.
#[allow(unused_variables)]
pub fn stage_order(stage: u32) -> &'static str {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Этап завершён?
#[allow(unused_variables)]
pub fn stage_complete(tests_ok: bool, ci_ok: bool, has_commit: bool) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Вопросы разбора.
#[allow(unused_variables)]
pub fn review_points(arch_drift: bool, adr_stale: bool, on_schedule: bool) -> Vec<String> {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Отставание плана.
#[allow(unused_variables)]
pub fn plan_delta(planned: u32, done: u32) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

// --- Урок 26.3. Выпуск ---

/// Задача 1. План выпуска.
pub fn release_stage() -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Гейт релиза.
#[allow(unused_variables)]
pub fn release_gate(tests: bool, clippy: bool, docs: bool, metadata: bool) -> Vec<String> {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Пункт README.
#[allow(unused_variables)]
pub fn readme_ok(has_title: bool, has_usage: bool, has_example: bool) -> bool {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. Артефакт релиза.
#[allow(unused_variables)]
pub fn release_artifact(kind: &str) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Тег версии.
#[allow(unused_variables)]
pub fn version_tag(prefix: &str, version: &str) -> String {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

// --- Урок 26.4. Защита ---

/// Задача 1. План защиты.
pub fn defense_stage() -> Vec<&'static str> {
    // TODO: решите задачу 1
    todo!("решите задачу 1")
}

/// Задача 2. Ответ с опорой.
#[allow(unused_variables)]
pub fn defense_answer(question: &str, support: &str) -> String {
    // TODO: решите задачу 2
    todo!("решите задачу 2")
}

/// Задача 3. Честность слабых мест.
#[allow(unused_variables)]
pub fn weakness_honest(known: bool, documented: bool) -> &'static str {
    // TODO: решите задачу 3
    todo!("решите задачу 3")
}

/// Задача 4. План роста.
#[allow(unused_variables)]
pub fn growth_plan(step: u32) -> &'static str {
    // TODO: решите задачу 4
    todo!("решите задачу 4")
}

/// Задача 5 со звёздочкой. Проверка демонстрации.
#[allow(unused_variables)]
pub fn demo_ready(
    scenario_rehearsed: bool,
    data_prepared: bool,
    time_5_10_min: bool,
) -> Vec<String> {
    // TODO: решите задачу 5
    todo!("решите задачу 5")
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "stages_tests.rs"]
mod tests;
