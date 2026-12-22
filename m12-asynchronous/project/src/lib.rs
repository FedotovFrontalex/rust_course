//! Сборщик данных по HTTP: скачивает адреса одновременно, с пределом числа
//! одновременных запросов, таймаутом на запрос и отменой по сигналу.
//!
//! Сеть спрятана за типажом [`Fetch`], поэтому сборка проверяется на подставном
//! источнике без сети — так делают тесты этого крейта.

pub mod collect;
pub mod fetch;
pub mod report;

pub use collect::collect;
pub use fetch::{Failure, Fetch, HttpFetcher};
pub use report::{Line, Outcome, Report};
