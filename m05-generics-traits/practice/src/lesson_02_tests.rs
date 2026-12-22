//! Тесты к задачам урока 5.2.

use super::*;

#[test]
fn describe_names_student() {
    let student = Student {
        name: String::from("Анна"),
    };
    assert_eq!(student.describe(), "студент Анна");
}

#[test]
fn describe_names_teacher_with_subject() {
    let teacher = Teacher {
        name: String::from("Борис"),
        subject: String::from("математика"),
    };
    assert_eq!(teacher.describe(), "преподаватель Борис, математика");
}

#[test]
fn titled_uses_default_announcement() {
    let film = Film {
        title: String::from("Метель"),
    };
    assert_eq!(film.title(), "Метель");
    assert_eq!(film.announcement(), "Объявление: Метель");
}

#[test]
fn urgent_overrides_announcement() {
    let urgent = Urgent {
        title: String::from("Пожар"),
    };
    assert_eq!(urgent.announcement(), "Срочно: Пожар");
}

#[test]
fn longest_name_finds_longest() {
    let pets = [
        Pet {
            name: String::from("кот"),
        },
        Pet {
            name: String::from("бегемот"),
        },
        Pet {
            name: String::from("пёс"),
        },
    ];
    assert_eq!(longest_name(&pets), "бегемот");
}

#[test]
fn greet_all_greets_every_item() {
    let pets = [
        Pet {
            name: String::from("кот"),
        },
        Pet {
            name: String::from("пёс"),
        },
    ];
    assert_eq!(greet_all(&pets), ["Привет, кот", "Привет, пёс"]);
}

#[test]
fn counted_counts_elements_and_chars() {
    assert_eq!(vec![1, 2, 3].count(), 3);
    assert_eq!(String::from("кот").count(), 3);
}
