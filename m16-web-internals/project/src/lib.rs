//! Мини-фреймворк: маршрутизатор, слои и тела ответов.
//!
//! Каркас уроков 16.4–16.6: служба-маршрутизатор с параметрами пути,
//! слой журнала и таймаут. Приложение — в `src/main.rs`; маршрутизатор
//! обобщён по телу запроса, поэтому логика проверяется в тестах на
//! телах в памяти, без сети.

pub mod body;
pub mod middleware;
pub mod pattern;
pub mod router;

pub use body::{text_response, BoxBody};
pub use middleware::{Expired, LogLayer, LogService, Timeout};
pub use pattern::{extract_params, matches, Params};
pub use router::{BoxFuture, Handler, RouteError, Router};
