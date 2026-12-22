//! Задачи урока 8.5. Workspace.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Рабочее пространство: крейты и их зависимости.
pub struct Workspace {
    /// Имена крейтов.
    pub crates: Vec<String>,
    /// Для каждого крейта — номера крейтов, от которых он зависит.
    pub uses: Vec<Vec<usize>>,
}

/// Номер крейта по имени.
#[allow(dead_code)]
fn index_of(space: &Workspace, name: &str) -> Option<usize> {
    for (index, crate_name) in space.crates.iter().enumerate() {
        if crate_name == name {
            return Some(index);
        }
    }
    None
}

/// Задача 1. Сколько крейтов использует данный; нет такого имени — `None`.
///
/// Пример: `core` с зависимостями `storage` и `text` даёт 2, `text` даёт 0.
#[allow(unused_variables)]
pub fn dependency_count(space: &Workspace, name: &str) -> Option<usize> {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Имена крейтов, которые зависят от данного напрямую, — по порядку списка.
///
/// Пример: `text` используют `core` и `storage`, `cli` — никто.
#[allow(unused_variables)]
pub fn dependents<'a>(space: &'a Workspace, name: &str) -> Vec<&'a str> {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Можно ли из крейта `from` дойти до `goal` — путь не короче одной связи.
///
/// Пример: из `cli` достижимы все крейты, из `text` — ни один.
#[allow(unused_variables)]
pub fn reaches(space: &Workspace, from: usize, goal: usize) -> bool {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. Зависит ли `from` от `target` — напрямую или через другие крейты.
/// Крейт считается использующим и самого себя.
///
/// Пример: `cli` использует `text`, `text` не использует `cli`.
#[allow(unused_variables)]
pub fn uses_crate(space: &Workspace, from: &str, target: &str) -> bool {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Есть ли цикл: крейт, зависящий от себя через других.
///
/// Пример: `a -> b -> c -> a` — цикл есть.
#[allow(unused_variables)]
pub fn has_cycle(space: &Workspace) -> bool {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
