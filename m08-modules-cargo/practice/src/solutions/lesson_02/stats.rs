//! Числа.

/// Задача 2.
pub(crate) fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

/// Задача 2.
pub fn average(values: &[i32]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(total(values) as f64 / values.len() as f64)
    }
}

/// Задача 5 со звёздочкой.
pub fn normalize(values: &[i32], low: i32, high: i32) -> Vec<f64> {
    if low == high {
        return vec![0.0; values.len()];
    }
    values.iter().map(|value| (value - low) as f64 / (high - low) as f64).collect()
}
