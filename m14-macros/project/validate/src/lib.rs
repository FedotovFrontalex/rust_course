//! Проверка данных макросом `derive(Validate)` — проект Модуля 14.
//!
//! Библиотека показывает, как выглядит крейт с собственным derive-макросом:
//! сам макрос живёт в крейте `validate_derive`, а здесь он подключён
//! зависимостью и переэкспортирован. Пользователю достаточно написать
//! `use validate::Validate;`.
//!
//! ```
//! use validate::Validate;
//!
//! #[derive(Validate)]
//! struct Report {
//!     #[validate(range(min = 0, max = 100))]
//!     load: u8,
//! }
//!
//! let report = Report { load: 150 };
//!
//! assert_eq!(
//!     report.validate(),
//!     Err(String::from("поле `load`: число вне диапазона (min = 0, max = 100)"))
//! );
//! ```

pub use validate_derive::Validate;

/// Заказ интернет-магазина — пример типа с правилами проверки.
#[derive(Debug, Validate)]
pub struct Order {
    /// Число единиц товара: от 1 до 1000.
    #[validate(range(min = 1, max = 1000))]
    pub quantity: u32,

    /// Имя покупателя: от 1 до 64 символов.
    #[validate(length(min = 1, max = 64))]
    pub customer: String,

    /// Комментарий к заказу: правил нет, поле может быть пустым.
    pub note: String,
}

impl Order {
    /// Создаёт заказ без комментария.
    pub fn new(quantity: u32, customer: impl Into<String>) -> Self {
        Self {
            quantity,
            customer: customer.into(),
            note: String::new(),
        }
    }
}
