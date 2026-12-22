//! Эталонные решения задач урока 3.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.

/// Участник группы.
pub struct Member {
    pub name: String,
    pub age: u8,
}

/// Задача 1.
pub fn make_member(name: String, age: u8) -> Member {
    Member { name, age }
}

/// Задача 2.
pub fn is_adult(member: &Member) -> bool {
    member.age >= 18
}

/// Задача 3.
pub fn celebrate_birthday(member: &mut Member) {
    member.age = member.age + 1;
}

/// Задача 4.
pub fn with_age(member: &Member, age: u8) -> Member {
    Member {
        name: member.name.clone(),
        age,
    }
}

/// Задача 5.
pub fn older<'a>(first: &'a Member, second: &'a Member) -> &'a Member {
    if second.age > first.age {
        second
    } else {
        first
    }
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
