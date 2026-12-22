//! Эталонные решения практических задач экзамена по модулю 6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions exam`.

/// Задача 1.
pub fn make_check(minimum: usize) -> impl Fn(&str) -> bool {
    move |text| text.chars().count() >= minimum
}

/// Задача 1.
pub fn count_valid(words: &[String], check: impl Fn(&str) -> bool) -> usize {
    let mut count = 0;
    for word in words.iter() {
        if check(word) {
            count += 1;
        }
    }
    count
}

/// Задача 2.
pub fn parse_scores(lines: &[String]) -> Vec<i32> {
    lines
        .iter()
        .filter_map(|line| line.split_once(':'))
        .filter_map(|(_, score)| score.trim().parse::<i32>().ok())
        .collect()
}

/// Задача 2.
pub fn total_score(lines: &[String]) -> i32 {
    parse_scores(lines).iter().sum()
}

/// Задача 2.
pub fn average_score(lines: &[String]) -> Option<f64> {
    let scores = parse_scores(lines);
    if scores.is_empty() {
        None
    } else {
        let total: i32 = scores.iter().sum();
        Some(f64::from(total) / scores.len() as f64)
    }
}

/// Задача 3.
#[allow(dead_code)]
pub struct Peaks<'a> {
    values: std::slice::Iter<'a, i32>,
    best: Option<i32>,
}

impl<'a> Peaks<'a> {
    /// Задача 3.
    pub fn new(values: &'a [i32]) -> Self {
        Peaks {
            values: values.iter(),
            best: None,
        }
    }
}

impl<'a> Iterator for Peaks<'a> {
    type Item = i32;

    /// Задача 3.
    fn next(&mut self) -> Option<i32> {
        let value = *self.values.next()?;
        self.best = Some(match self.best {
            Some(best) if best > value => best,
            _ => value,
        });
        self.best
    }
}

#[cfg(test)]
#[path = "../exam_tests.rs"]
mod tests;
