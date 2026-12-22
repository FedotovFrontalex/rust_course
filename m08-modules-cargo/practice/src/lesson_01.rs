//! Задачи урока 8.1. Модули.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Магазин: модуль с подмодулями.
pub mod shop {
    /// Цены.
    pub mod prices {
        /// Задача 1. Цена с налогом 20%.
        ///
        /// Пример: для 100 получается 120.
        #[allow(unused_variables)]
        pub fn with_vat(price: u32) -> u32 {
            // TODO: решите задачу
            todo!()
        }

        /// Задача 1. Цена со скидкой в процентах.
        ///
        /// Пример: для 200 и скидки 25 получается 150.
        #[allow(unused_variables)]
        pub fn discounted(price: u32, percent: u32) -> u32 {
            // TODO: решите задачу
            todo!()
        }
    }

    /// Склад.
    pub mod stock {
        /// Задача 2. Суммарное количество товара.
        ///
        /// Пример: для 2, 5 и 1 получается 8.
        #[allow(unused_variables)]
        pub fn total(amounts: &[u32]) -> u32 {
            // TODO: решите задачу
            todo!()
        }

        /// Задача 2. Есть ли товар, которого меньше `minimum`.
        ///
        /// Пример: для 2, 5 и 1 при минимуме 2 нехватка есть.
        #[allow(unused_variables)]
        pub fn is_short(amounts: &[u32], minimum: u32) -> bool {
            // TODO: решите задачу
            todo!()
        }

        /// Сверка остатков.
        pub mod audit {
            /// Задача 4. Сумма с резервом: итог родительского модуля плюс 10.
            ///
            /// Пример: для 2, 5 и 1 получается 18.
            #[allow(unused_variables)]
            pub fn total_with_reserve(amounts: &[u32]) -> u32 {
                // TODO: обратитесь к total через super::
                todo!()
            }
        }
    }

    /// Чеки.
    pub mod receipts {
        /// Задача 3. Строка чека.
        ///
        /// Пример: для 200 и скидки 25 получается
        /// «Было 200, скидка 25%, к оплате 150».
        #[allow(unused_variables)]
        pub fn line(price: u32, percent: u32) -> String {
            // TODO: подключите модуль prices словом use и решите задачу
            todo!()
        }
    }

    /// Сводка.
    pub mod summary {
        /// Задача 5 со звёздочкой. Стоимость корзины: количество товара,
        /// умноженное на цену со скидкой.
        ///
        /// Пример: для товаров 2, 5 и 1, цены 100 и скидки 10 получается 720.
        #[allow(unused_variables)]
        pub fn basket(amounts: &[u32], price: u32, percent: u32) -> u32 {
            // TODO: подключите модули prices и stock и решите задачу
            todo!()
        }
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
