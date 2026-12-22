//! Эталонные решения задач урока 8.1.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_01`.
//!
//! Абсолютные пути в решениях начинаются с `crate::solutions::lesson_01`:
//! это отдельная копия модуля, а по пути `crate::lesson_01` лежат заготовки.

/// Магазин.
pub mod shop {
    /// Цены.
    pub mod prices {
        /// Задача 1.
        pub fn with_vat(price: u32) -> u32 {
            price * 120 / 100
        }

        /// Задача 1.
        pub fn discounted(price: u32, percent: u32) -> u32 {
            price * (100 - percent) / 100
        }
    }

    /// Склад.
    pub mod stock {
        /// Задача 2.
        pub fn total(amounts: &[u32]) -> u32 {
            amounts.iter().sum()
        }

        /// Задача 2.
        pub fn is_short(amounts: &[u32], minimum: u32) -> bool {
            amounts.iter().any(|amount| *amount < minimum)
        }

        /// Сверка остатков.
        pub mod audit {
            /// Задача 4.
            pub fn total_with_reserve(amounts: &[u32]) -> u32 {
                super::total(amounts) + 10
            }
        }
    }

    /// Чеки.
    pub mod receipts {
        use crate::solutions::lesson_01::shop::prices;

        /// Задача 3.
        pub fn line(price: u32, percent: u32) -> String {
            let payable = prices::discounted(price, percent);
            format!("Было {price}, скидка {percent}%, к оплате {payable}")
        }
    }

    /// Сводка.
    pub mod summary {
        use crate::solutions::lesson_01::shop::{prices, stock};

        /// Задача 5 со звёздочкой.
        pub fn basket(amounts: &[u32], price: u32, percent: u32) -> u32 {
            stock::total(amounts) * prices::discounted(price, percent)
        }
    }
}

#[cfg(test)]
#[path = "../lesson_01_tests.rs"]
mod tests;
