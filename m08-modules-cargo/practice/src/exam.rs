//! Практические задачи экзамена по модулю 8.
//!
//! Проверка из папки `practice`: `cargo test exam`.

/// Единицы измерения: модуль с подмодулями.
pub mod units {
    /// Длина.
    pub mod length {
        /// Задача 1. Метры в футы.
        ///
        /// Пример: 10 метров — это 32.8084 фута.
        #[allow(unused_variables)]
        pub fn meters_to_feet(meters: f64) -> f64 {
            // TODO: решите задачу
            todo!()
        }
    }

    /// Температура.
    pub mod temperature {
        /// Задача 1. Цельсии в фаренгейты.
        ///
        /// Пример: 100 C — это 212 F.
        #[allow(unused_variables)]
        pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
            // TODO: решите задачу
            todo!()
        }
    }

    /// Задача 1. Строка вида «10 м = 32.81 фт; 100 C = 212 F».
    ///
    /// Функцию `length` вызовите по относительному пути,
    /// функцию `temperature` — по абсолютному, от `crate::`.
    #[allow(unused_variables)]
    pub fn describe(meters: f64, celsius: f64) -> String {
        // TODO: решите задачу
        todo!()
    }
}

/// Реэкспорт: функция доступна прямо из корня файла.
pub use units::length::meters_to_feet;

/// Задача 2. Текст диапазона для записи карета.
///
/// Пример: `(1, 4, 2)` даёт ">=1.4.2, <2.0.0", `(0, 8, 0)` — ">=0.8.0, <0.9.0",
/// `(0, 0, 3)` — ">=0.0.3, <0.0.4".
#[allow(unused_variables)]
pub fn requirement_text(version: (u32, u32, u32)) -> String {
    // TODO: решите задачу
    todo!()
}

/// Рабочее пространство: крейты и их зависимости.
pub struct Workspace {
    /// Имена крейтов.
    pub crates: Vec<String>,
    /// Для каждого крейта — номера крейтов, от которых он зависит.
    pub uses: Vec<Vec<usize>>,
}

/// Задача 3. Порядок сборки: каждый крейт после своих зависимостей.
///
/// Пример: `cli` зависит от `core`, `core` — от `storage` и `text`,
/// `storage` — от `text`; получается `text, storage, core, cli`.
#[allow(unused_variables)]
pub fn build_order(space: &Workspace) -> Vec<&str> {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "exam_tests.rs"]
mod tests;
