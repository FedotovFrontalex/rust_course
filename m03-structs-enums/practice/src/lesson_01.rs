//! Задачи урока 3.1. Структуры.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Участник группы.
pub struct Member {
    pub name: String,
    pub age: u8,
}

/// Задача 1. Новый участник.
///
/// Создайте и верните структуру `Member`, пользуясь сокращённой записью полей.
///
/// Пример: `make_member(String::from("Анна"), 20)` возвращает участника
/// с именем «Анна» и возрастом 20.
#[allow(unused_variables)]
pub fn make_member(name: String, age: u8) -> Member {
    // TODO: верните Member { name, age }
    todo!()
}

/// Задача 2. Совершеннолетие.
///
/// Верните `true`, если участнику уже исполнилось 18.
///
/// Пример: для возраста 20 функция возвращает `true`, для 17 — `false`.
#[allow(unused_variables)]
pub fn is_adult(member: &Member) -> bool {
    // TODO: сравните member.age с числом 18
    todo!()
}

/// Задача 3. День рождения.
///
/// Увеличьте возраст участника на один год.
///
/// Пример: участник с возрастом 19 после вызова имеет возраст 20.
#[allow(unused_variables)]
pub fn celebrate_birthday(member: &mut Member) {
    // TODO: member.age = member.age + 1
}

/// Задача 4. Тот же человек, другой возраст.
///
/// Верните новый `Member` с тем же именем и новым возрастом.
/// Исходный участник остаётся без изменений.
///
/// Пример: для участника «Анна» с возрастом 20 и нового возраста 21
/// возвращается участник «Анна» с возрастом 21.
#[allow(unused_variables)]
pub fn with_age(member: &Member, age: u8) -> Member {
    // TODO: имя — это String, а у вас ссылка: понадобится member.name.clone()
    todo!()
}

/// Задача 5 со звёздочкой. Кто старше.
///
/// Верните ссылку на того, кто старше; при равенстве — на первого.
///
/// Пример: для «Анны» (20 лет) и «Бориса» (22 года) возвращается Борис.
#[allow(unused_variables)]
pub fn older<'a>(first: &'a Member, second: &'a Member) -> &'a Member {
    // TODO: верните second, если он старше, иначе first
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
