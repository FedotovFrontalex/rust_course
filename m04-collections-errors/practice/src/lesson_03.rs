//! Задачи урока 4.3. Строки на практике.
//!
//! Проверка из папки `practice`: `cargo test lesson_03`.

/// Задача 1. Все числа строки.
///
/// Верните `Some` с вектором чисел, записанных в строке через пробел.
/// Если хотя бы одно слово не разбирается в `i32`, верните `None`.
///
/// Пример: для «10 20 30» результат — `Some` с вектором `[10, 20, 30]`.
#[allow(unused_variables)]
pub fn parse_all(line: &str) -> Option<Vec<i32>> {
    // TODO: в цикле по словам проверьте if let Ok(number) = word.parse::<i32>()
    todo!()
}

/// Задача 2. Один пробел между словами.
///
/// Верните новую строку: слова разделены одним пробелом,
/// пробелов по краям нет.
///
/// Пример: «  кот   пёс  кит » превращается в «кот пёс кит».
#[allow(unused_variables)]
pub fn normalize_spaces(text: &str) -> String {
    // TODO: соберите слова в Vec и соедините их через join(" ")
    todo!()
}

/// Задача 3. Имя файла.
///
/// Верните последний компонент пути, разделённого знаком `/`,
/// или `None`, если он пуст.
///
/// Пример: для «src/main.rs» результат — `Some("main.rs")`.
#[allow(unused_variables)]
pub fn short_name(path: &str) -> Option<&str> {
    // TODO: переберите path.split('/'), сохраняя компонент в переменную
    todo!()
}

/// Задача 4. Пустой ли ввод.
///
/// Верните `Some` с текстом без пробелов по краям
/// или `None`, если после очистки ничего не осталось.
///
/// Пример: «  привет  » даёт `Some` со строкой «привет».
#[allow(unused_variables)]
pub fn clean_line(text: &str) -> Option<String> {
    // TODO: let trimmed = text.trim(); проверьте is_empty()
    todo!()
}

/// Задача 5 со звёздочкой. Имя и возраст.
///
/// Верните `Some` с парой «имя — возраст» из строки вида «Мария 30».
/// Если пробела нет или возраст не разбирается, верните `None`.
///
/// Пример: «Мария 30» даёт `Some` с парой («Мария», 30).
#[allow(unused_variables)]
pub fn parse_name_age(text: &str) -> Option<(String, i32)> {
    // TODO: trim, затем split_once(' '), затем parse::<i32>()
    // TODO: каждую проверку удобно сделать через let … else { return None; };
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_03_tests.rs"]
mod tests;
