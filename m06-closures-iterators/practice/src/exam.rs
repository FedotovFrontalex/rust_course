//! Практические задачи экзамена по модулю 6.
//!
//! Проверка из папки `practice`: `cargo test exam`.

/// Задача 1. Замыкание-проверка: в тексте не меньше `minimum` символов.
///
/// Пример: для минимума 4 слово «пёсик» проходит, «кот» — нет.
#[allow(unused_variables)]
pub fn make_check(minimum: usize) -> impl Fn(&str) -> bool {
    // TODO: решите задачу
    #[allow(unused_variables)]
    move |text| -> bool { todo!("решите задачу") }
}

/// Задача 1. Количество слов, прошедших проверку.
///
/// Пример: для «кот», «пёсик» и «бык» с минимумом 4 проходит одно слово.
#[allow(unused_variables)]
pub fn count_valid(words: &[String], check: impl Fn(&str) -> bool) -> usize {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Все числа из строк вида «имя:число»; строки без числа пропускаются.
///
/// Пример: «Анна:80» даёт 80, «Борис: 95» даёт 95, «Вера:—» пропускается.
#[allow(unused_variables)]
pub fn parse_scores(lines: &[String]) -> Vec<i32> {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Сумма всех чисел журнала; если чисел нет — 0.
///
/// Пример: для 80 и 95 сумма равна 175.
#[allow(unused_variables)]
pub fn total_score(lines: &[String]) -> i32 {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Среднее чисел журнала; если чисел нет — `None`.
///
/// Пример: для 80 и 95 среднее равно 87.5.
#[allow(unused_variables)]
pub fn average_score(lines: &[String]) -> Option<f64> {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Итератор по нарастающему максимуму.
#[allow(dead_code)]
pub struct Peaks<'a> {
    values: std::slice::Iter<'a, i32>,
    best: Option<i32>,
}

impl<'a> Peaks<'a> {
    /// Создаёт итератор по значениям среза.
    pub fn new(values: &'a [i32]) -> Self {
        Peaks {
            values: values.iter(),
            best: None,
        }
    }
}

impl<'a> Iterator for Peaks<'a> {
    type Item = i32;

    /// Задача 3. После каждого элемента отдаёт наибольшее из прочитанных.
    fn next(&mut self) -> Option<i32> {
        // TODO: решите задачу
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
