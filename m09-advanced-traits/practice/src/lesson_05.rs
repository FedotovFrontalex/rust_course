//! Задачи урока 9.5. Проектирование API.
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.

/// Задача в списке дел.
pub struct Task {
    /// Название.
    title: String,
}

impl Task {
    /// Задача 1. Создаёт задачу.
    #[allow(unused_variables)]
    pub fn new(title: impl Into<String>) -> Self {
        // TODO: решите задачу 1
        todo!()
    }

    /// Задача 1. Переименовывает задачу.
    #[allow(unused_variables)]
    pub fn rename(&mut self, title: impl Into<String>) {
        // TODO: решите задачу 1
        todo!()
    }

    /// Название.
    pub fn title(&self) -> &str {
        &self.title
    }
}

/// Задача 2. Число строк, содержащих фрагмент.
#[allow(unused_variables)]
pub fn count_matches(lines: &[String], query: impl AsRef<str>) -> usize {
    // TODO: решите задачу 2
    todo!()
}

/// Способ закодировать текст.
pub trait Codec {
    /// Кодированный текст.
    fn encode(&self, text: &str) -> String;
}

/// Заглавные буквы.
pub struct Upper;

impl Codec for Upper {
    fn encode(&self, text: &str) -> String {
        text.to_uppercase()
    }
}

/// Каждая буква заменена звёздочкой.
pub struct Mask;

impl Codec for Mask {
    fn encode(&self, text: &str) -> String {
        "*".repeat(text.chars().count())
    }
}

/// Текст без изменений.
pub struct Plain;

impl Codec for Plain {
    fn encode(&self, text: &str) -> String {
        String::from(text)
    }
}

/// Задача 3. Кодирует обобщённым способом.
#[allow(unused_variables)]
pub fn encode_generic<C: Codec>(codec: &C, text: &str) -> String {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 3. Кодирует через типаж-объект.
#[allow(unused_variables)]
pub fn encode_dynamic(codec: &dyn Codec, text: &str) -> String {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 3. Применяет каждый кодек из списка.
#[allow(unused_variables)]
pub fn encode_all(codecs: &[Box<dyn Codec>], text: &str) -> Vec<String> {
    // TODO: решите задачу 3
    todo!()
}

/// Уведомления с уровнем важности.
pub mod alerts {
    /// Уровень важности. Типаж запечатан: реализуйте его только внутри этого модуля.
    pub trait Priority: private::Sealed {
        /// Чем больше, тем важнее.
        fn level(&self) -> u8;
    }

    /// Срочное уведомление.
    pub struct Urgent;

    impl Priority for Urgent {
        fn level(&self) -> u8 {
            2
        }
    }

    /// Обычное уведомление.
    pub struct Regular;

    impl Priority for Regular {
        fn level(&self) -> u8 {
            1
        }
    }

    // Задача 4. Объявите здесь struct `Reminder` и реализуйте для него `Priority`
    // с уровнем 0.

    mod private {
        /// Печать: реализовать её можно только внутри этого модуля.
        pub trait Sealed {}

        impl Sealed for super::Urgent {}
        impl Sealed for super::Regular {}
        // Задача 4. Добавьте сюда impl Sealed для super::Reminder.
    }
}

/// Задача 5 со звёздочкой. Отдаёт кодек по имени.
#[allow(unused_variables)]
pub fn codec_by_name(name: &str) -> Box<dyn Codec> {
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
