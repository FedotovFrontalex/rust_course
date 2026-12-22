//! Задачи урока 6.1. Замыкания.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Масштабирование.
///
/// Верните новый вектор, в котором каждый элемент умножен на множитель.
/// Внутри объявите замыкание, захватывающее множитель.
///
/// Пример: `scaled(&[1, 2, 3], 3)` даёт `[3, 6, 9]`.
#[allow(unused_variables)]
pub fn scaled(values: &[i32], factor: i32) -> Vec<i32> {
    // TODO: let scale = |value| value * factor; цикл for и push
    todo!()
}

/// Задача 2. Счётчик вызовов.
///
/// Верните число вызовов: объявите счётчик, замыкание, которое увеличивает
/// его на единицу, и вызовите замыкание `times` раз.
///
/// Пример: `count_calls(5)` даёт 5.
#[allow(unused_variables)]
pub fn count_calls(times: usize) -> usize {
    // TODO: let mut calls = 0; let mut tick = || calls += 1; цикл
    todo!()
}

/// Задача 3. Сортировка по длине.
///
/// Отсортируйте слова от коротких к длинным.
///
/// Пример: «бегемот», «кот», «пёс» встают в порядок «кот», «пёс», «бегемот».
#[allow(unused_variables)]
pub fn sort_by_length(words: &mut [String]) {
    // TODO: words.sort_by_key(|word| word.len())
    todo!()
}

/// Задача 4. Чётные вперёд.
///
/// Отсортируйте числа так, чтобы чётные стояли первыми, а внутри каждой
/// группы сохранился прежний порядок.
///
/// Пример: `[3, 9, 1, 2, 8]` превращается в `[2, 8, 3, 9, 1]`.
#[allow(unused_variables)]
pub fn sort_even_first(numbers: &mut [i32]) {
    // TODO: numbers.sort_by_key(|value| value % 2 != 0)
    todo!()
}

/// Задача 5 со звёздочкой. Функция-фабрика.
///
/// Верните замыкание, которое приписывает префикс к любому тексту.
/// Замыкание должно пережить вызов `make_prefixer` и работать много раз.
///
/// Пример: для префикса «Задача: » замыкание даёт «Задача: убрать».
#[allow(unused_variables)]
pub fn make_prefixer(prefix: String) -> impl Fn(&str) -> String {
    // TODO: move |text| format!("{}{}", prefix, text)
    #[allow(unused_variables)]
    move |text| -> String { todo!("решите задачу") }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
