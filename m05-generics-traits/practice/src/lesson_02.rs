//! Задачи урока 5.2. Типажи.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

/// Умение описать себя одной строкой.
pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Student {
    pub name: String,
}

pub struct Teacher {
    pub name: String,
    pub subject: String,
}

/// Задача 1. Студент описывается строкой «студент Анна».
impl Describe for Student {
    fn describe(&self) -> String {
        // TODO: format!("студент {}", self.name)
        todo!()
    }
}

/// Задача 1. Преподаватель — строкой «преподаватель Борис, математика».
impl Describe for Teacher {
    fn describe(&self) -> String {
        // TODO: format!("преподаватель {}, {}", self.name, self.subject)
        todo!()
    }
}

/// Заголовок и объявление: `announcement` уже имеет тело по умолчанию.
pub trait Titled {
    fn title(&self) -> String;

    fn announcement(&self) -> String {
        format!("Объявление: {}", self.title())
    }
}

pub struct Film {
    pub title: String,
}

pub struct Urgent {
    pub title: String,
}

/// Задача 2. Реализуйте `title`; `announcement` останется по умолчанию.
impl Titled for Film {
    fn title(&self) -> String {
        // TODO: self.title.clone()
        todo!()
    }
}

/// Задача 2. Реализуйте `title` и переопределите `announcement`:
/// строка «Срочно: Пожар».
impl Titled for Urgent {
    fn title(&self) -> String {
        // TODO: self.title.clone()
        todo!()
    }

    fn announcement(&self) -> String {
        // TODO: format!("Срочно: {}", self.title())
        todo!()
    }
}

/// Умение называть своё имя.
pub trait Named {
    fn name(&self) -> String;
}

pub struct Pet {
    pub name: String,
}

impl Named for Pet {
    fn name(&self) -> String {
        self.name.clone()
    }
}

/// Задача 3. Самое длинное имя.
///
/// Пример: для «кот», «бегемот», «пёс» результат — «бегемот».
#[allow(unused_variables)]
pub fn longest_name<T: Named>(items: &[T]) -> String {
    // TODO: начните с items[0].name() и сравнивайте длины
    todo!()
}

/// Задача 4. Приветствие всем: «Привет, кот» для каждого.
#[allow(unused_variables)]
pub fn greet_all<T>(items: &[T]) -> Vec<String>
where
    T: Named,
{
    // TODO: соберите format!("Привет, {}", item.name()) в вектор
    todo!()
}

/// Умение считать.
pub trait Counted {
    fn count(&self) -> usize;
}

/// Задача 5 со звёздочкой. Число элементов вектора.
impl<T> Counted for Vec<T> {
    fn count(&self) -> usize {
        // TODO: self.len()
        todo!()
    }
}

/// Задача 5 со звёздочкой. Число символов строки.
impl Counted for String {
    fn count(&self) -> usize {
        // TODO: self.chars().count()
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
