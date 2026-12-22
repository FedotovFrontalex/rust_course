//! Оптимизация парсера: исходная и оптимизированная версии.

pub mod model;
pub mod optimized;
pub mod original;

pub use model::{Entry, ParseError};
pub use optimized::parse_optimized;
pub use original::parse_original;
