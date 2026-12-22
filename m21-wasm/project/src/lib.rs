//! Конвертер единиц: чистая логика и экспорты для браузера.

pub mod converter;
pub mod units;

pub use units::{convert, ConvertError, Unit};
