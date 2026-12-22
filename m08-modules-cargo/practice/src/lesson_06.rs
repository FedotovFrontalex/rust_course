//! Задачи урока 8.6. Выбор зависимостей.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

/// Сведения о крейте, которые видит посетитель crates.io.
pub struct CrateInfo {
    /// Имя крейта.
    pub name: String,
    /// Число загрузок.
    pub downloads: u32,
    /// Сколько дней назад вышел последний релиз.
    pub days_since_release: u32,
    /// Число открытых вопросов.
    pub open_issues: u32,
    /// Число закрытых вопросов.
    pub closed_issues: u32,
    /// Есть ли документация с примерами.
    pub has_docs: bool,
    /// Ведёт ли ссылка на репозиторий в существующий проект.
    pub has_repo: bool,
    /// Число зависимостей.
    pub dependencies: u32,
}

/// Задача 1. Крейт зрелый: документация, репозиторий, свежий релиз
/// (не позже года) и не меньше тысячи загрузок.
#[allow(unused_variables)]
pub fn is_mature(info: &CrateInfo) -> bool {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Доля открытых вопросов среди всех; нет вопросов — `None`.
///
/// Пример: 5 открытых и 120 закрытых дают 0.04.
#[allow(unused_variables)]
pub fn open_share(info: &CrateInfo) -> Option<f64> {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Тревожные признаки — в порядке условия: «нет документации»,
/// «нет репозитория», «давно не обновлялся», «много зависимостей»,
/// «много открытых вопросов».
#[allow(unused_variables)]
pub fn risk_flags(info: &CrateInfo) -> Vec<&'static str> {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. «Подходит», «с осторожностью» или «ищите другой» — по числу признаков.
#[allow(unused_variables)]
pub fn verdict(info: &CrateInfo) -> &'static str {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Имя крейта с наименьшим числом признаков;
/// пустой срез даёт `None`.
#[allow(unused_variables)]
pub fn pick(infos: &[CrateInfo]) -> Option<&str> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
