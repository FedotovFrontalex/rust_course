//! Эталонные решения практических задач экзамена по модулю 8.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.
//!
//! Абсолютный путь в `describe` начинается с `crate::solutions::exam`:
//! это копия модуля, а по пути `crate::exam` лежат заготовки.

/// Единицы измерения: модуль с подмодулями.
pub mod units {
    /// Длина.
    pub mod length {
        /// Задача 1.
        pub fn meters_to_feet(meters: f64) -> f64 {
            meters * 3.28084
        }
    }

    /// Температура.
    pub mod temperature {
        /// Задача 1.
        pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
            celsius * 9.0 / 5.0 + 32.0
        }
    }

    /// Задача 1.
    pub fn describe(meters: f64, celsius: f64) -> String {
        let feet = length::meters_to_feet(meters);
        let to_fahrenheit = crate::solutions::exam::units::temperature::celsius_to_fahrenheit;
        let fahrenheit = to_fahrenheit(celsius);
        format!("{meters} м = {feet:.2} фт; {celsius} C = {fahrenheit} F")
    }
}

/// Реэкспорт: функция доступна прямо из корня файла.
pub use units::length::meters_to_feet;

/// Задача 2.
pub fn requirement_text(version: (u32, u32, u32)) -> String {
    let (major, minor, patch) = version;
    let upper = if major != 0 {
        format!("{}.0.0", major + 1)
    } else if minor != 0 {
        format!("0.{}.0", minor + 1)
    } else {
        format!("0.0.{}", patch + 1)
    };
    format!(">={major}.{minor}.{patch}, <{upper}")
}

/// Рабочее пространство: крейты и их зависимости.
pub struct Workspace {
    /// Имена крейтов.
    pub crates: Vec<String>,
    /// Для каждого крейта — номера крейтов, от которых он зависит.
    pub uses: Vec<Vec<usize>>,
}

/// Задача 3.
pub fn build_order(space: &Workspace) -> Vec<&str> {
    let mut visited = vec![false; space.crates.len()];
    let mut order = Vec::new();
    while order.len() < space.crates.len() {
        for (index, uses) in space.uses.iter().enumerate() {
            if visited[index] {
                continue;
            }
            if uses.iter().all(|dependency| visited[*dependency]) {
                visited[index] = true;
                order.push(space.crates[index].as_str());
            }
        }
    }
    order
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
