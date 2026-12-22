//! Эталонные решения задач урока 8.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Рабочее пространство: крейты и их зависимости.
pub struct Workspace {
    /// Имена крейтов.
    pub crates: Vec<String>,
    /// Для каждого крейта — номера крейтов, от которых он зависит.
    pub uses: Vec<Vec<usize>>,
}

/// Номер крейта по имени.
fn index_of(space: &Workspace, name: &str) -> Option<usize> {
    for (index, crate_name) in space.crates.iter().enumerate() {
        if crate_name == name {
            return Some(index);
        }
    }
    None
}

/// Задача 1.
pub fn dependency_count(space: &Workspace, name: &str) -> Option<usize> {
    let index = index_of(space, name)?;
    Some(space.uses[index].len())
}

/// Задача 2.
pub fn dependents<'a>(space: &'a Workspace, name: &str) -> Vec<&'a str> {
    let mut names = Vec::new();
    if let Some(target) = index_of(space, name) {
        for (index, uses) in space.uses.iter().enumerate() {
            if uses.contains(&target) {
                names.push(space.crates[index].as_str());
            }
        }
    }
    names
}

/// Задача 3.
pub fn reaches(space: &Workspace, from: usize, goal: usize) -> bool {
    let mut visited = vec![false; space.crates.len()];
    let mut stack = space.uses[from].clone();
    while let Some(current) = stack.pop() {
        if current == goal {
            return true;
        }
        if visited[current] {
            continue;
        }
        visited[current] = true;
        for next in &space.uses[current] {
            stack.push(*next);
        }
    }
    false
}

/// Задача 4.
pub fn uses_crate(space: &Workspace, from: &str, target: &str) -> bool {
    match (index_of(space, from), index_of(space, target)) {
        (Some(start), Some(goal)) => start == goal || reaches(space, start, goal),
        _ => false,
    }
}

/// Задача 5 со звёздочкой.
pub fn has_cycle(space: &Workspace) -> bool {
    for start in 0..space.crates.len() {
        if reaches(space, start, start) {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
