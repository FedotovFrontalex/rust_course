//! Задачи урока 3.5. Образцы.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Точка на плоскости.
#[derive(Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Задача 1. Где точка.
///
/// Обе координаты нули — «центр»; нулевой `x` — «ось Y»;
/// нулевой `y` — «ось X»; иначе — «между осями».
///
/// Пример: для точки (0, 5) функция возвращает «ось Y».
#[allow(unused_variables)]
pub fn axis_name(point: &Point) -> &'static str {
    // TODO: match point { Point { x: 0, y: 0 } => "центр", ... }
    todo!()
}

/// Задача 2. Характеристика числа.
///
/// Отрицательное — «минус»; ноль — «ноль»; положительное чётное —
/// «чётный плюс»; положительное нечётное — «нечётный плюс».
///
/// Пример: `sign_class(8)` возвращает «чётный плюс».
#[allow(unused_variables)]
pub fn sign_class(number: i32) -> &'static str {
    // TODO: напишите ветки с условиями: n if n < 0
    todo!()
}

/// Задача 3. Согласие.
///
/// Верните `true` для «да», «yes» и «y», для любого другого текста — `false`.
///
/// Пример: `is_agreement("yes")` возвращает `true`.
#[allow(unused_variables)]
pub fn is_agreement(command: &str) -> bool {
    // TODO: одна строка с matches! и знаком |
    todo!()
}

/// Задача 4. Удвоить положительное.
///
/// Если числа нет, верните `None`. Если число положительное — верните
/// его удвоенным. Остальные числа верните как есть.
///
/// Пример: для `Some(5)` функция возвращает `Some(10)`.
#[allow(unused_variables)]
pub fn double_positive(value: Option<i32>) -> Option<i32> {
    // TODO: let Some(number) = value else { return None; };
    todo!()
}

/// Задача 5 со звёздочкой. Задом наперёд.
///
/// Верните новую строку с символами текста в обратном порядке.
///
/// Пример: `reverse("кот")` возвращает «ток».
#[allow(unused_variables)]
pub fn reverse(text: &str) -> String {
    // TODO: скопируйте текст: text.to_string()
    // TODO: цикл while let с source.pop() снимает символы с конца
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
