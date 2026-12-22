//! Задачи урока 3.3. Перечисления.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Оценка за работу.
#[derive(Debug, PartialEq)]
pub enum Mark {
    /// Отлично: число баллов.
    Excellent(u8),
    Good,
    Satisfactory,
    /// Не зачтено: комментарий преподавателя.
    Fail(String),
}

/// Число часов по дням недели, начиная с понедельника.
pub const DAY_HOURS: [u32; 7] = [8, 8, 8, 7, 6, 0, 0];

/// Задача 1. Оценка по баллам.
///
/// 95 и выше — «отлично» с числом баллов; от 75 до 94 — «хорошо»;
/// от 60 до 74 — «удовлетворительно»; ниже 60 — «не зачтено»
/// с комментарием «Пересдать».
///
/// Пример: `mark_from_score(95)` возвращает `Mark::Excellent(95)`,
/// а `mark_from_score(59)` — `Mark::Fail` с текстом «Пересдать».
#[allow(unused_variables)]
pub fn mark_from_score(score: u8) -> Mark {
    // TODO: сравните score с порогами 95, 75 и 60
    todo!()
}

/// Задача 2. Наибольшее число.
///
/// Верните наибольшее число среза или `None`, если срез пуст.
///
/// Пример: для `[3, 9, 1]` функция возвращает `Some(9)`.
#[allow(unused_variables)]
pub fn max_of(values: &[i32]) -> Option<i32> {
    // TODO: для пустого среза верните None
    // TODO: найдите наибольшее число и верните Some(best)
    todo!()
}

/// Задача 3. Режим дня.
///
/// Функция получает номер дня недели. Верните `Some` с числом часов
/// из `DAY_HOURS`; для неверного номера — `None`.
///
/// Пример: `hours_of(0)` возвращает `Some(8)`, а `hours_of(7)` — `None`.
#[allow(unused_variables)]
pub fn hours_of(day: usize) -> Option<u32> {
    // TODO: номер верен, если он меньше DAY_HOURS.len()
    todo!()
}

/// Задача 4. Сколько отличных работ.
///
/// Верните, сколько оценок равны `Mark::Excellent` с данным числом баллов.
///
/// Пример: для оценок `Excellent(95)`, `Good`, `Excellent(95)` и числа 95
/// функция возвращает 2.
#[allow(unused_variables)]
pub fn count_excellent(marks: &[Mark], score: u8) -> usize {
    // TODO: в цикле сравните каждую оценку с Mark::Excellent(score)
    todo!()
}

/// Задача 5 со звёздочкой. Номер слова.
///
/// Верните `Some` с номером слова в тексте — начиная с единицы, —
/// если оно встречается; иначе `None`.
///
/// Пример: `find_word("кот пёс кит", "кит")` возвращает `Some(3)`.
#[allow(unused_variables)]
pub fn find_word(text: &str, word: &str) -> Option<usize> {
    // TODO: перебирайте слова методом split_whitespace и ведите счётчик
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
