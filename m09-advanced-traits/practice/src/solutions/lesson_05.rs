//! Эталонные решения задач урока 9.5.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача в списке дел.
pub struct Task {
    /// Название.
    title: String,
}

impl Task {
    /// Задача 1. Литерал и готовая строка одинаково годятся.
    pub fn new(title: impl Into<String>) -> Self {
        Task {
            title: title.into(),
        }
    }

    /// Задача 1.
    pub fn rename(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Название.
    pub fn title(&self) -> &str {
        &self.title
    }
}

/// Задача 2. Чтение через заимствование, без копий.
pub fn count_matches(lines: &[String], query: impl AsRef<str>) -> usize {
    let query = query.as_ref();
    lines.iter().filter(|line| line.contains(query)).count()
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

/// Задача 3. Статическая диспетчеризация.
pub fn encode_generic<C: Codec>(codec: &C, text: &str) -> String {
    codec.encode(text)
}

/// Задача 3. Динамическая диспетчеризация.
pub fn encode_dynamic(codec: &dyn Codec, text: &str) -> String {
    codec.encode(text)
}

/// Задача 3.
pub fn encode_all(codecs: &[Box<dyn Codec>], text: &str) -> Vec<String> {
    codecs.iter().map(|codec| codec.encode(text)).collect()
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

    /// Напоминание.
    pub struct Reminder;

    /// Задача 4. Тип и реализация — внутри модуля `alerts`.
    impl Priority for Reminder {
        fn level(&self) -> u8 {
            0
        }
    }

    mod private {
        /// Печать: реализовать её можно только внутри этого модуля.
        pub trait Sealed {}

        impl Sealed for super::Urgent {}
        impl Sealed for super::Regular {}
        /// Задача 4. Печать для нового типа.
        impl Sealed for super::Reminder {}
    }
}

/// Задача 5 со звёздочкой. Конкретный тип выбирается во время выполнения.
pub fn codec_by_name(name: &str) -> Box<dyn Codec> {
    match name {
        "upper" => Box::new(Upper),
        "mask" => Box::new(Mask),
        _ => Box::new(Plain),
    }
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
