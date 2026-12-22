//! Задачи урока 16.5. «Абстракция `Service` из Tower».
//!
//! Проверка из папки `practice`: `cargo test lesson_05`.
//!
//! Службы и обёртки на строках: приветствие, журнал со счётчиком, таймаут,
//! лимит и лимит с окном. Задача 5 — со звёздочкой.

use std::convert::Infallible;
use std::future::Future;
use std::task::{Context, Poll};
use std::pin::Pin;
use std::time::Duration;

use tower_layer::Layer;
use tower_service::Service;

/// Задача 1. Приветствие как служба.
#[derive(Debug)]
pub struct Hello {
    /// Начало ответа перед именем.
    pub prefix: String,
}

impl Service<String> for Hello {
    type Response = String;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<String, Infallible>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }

    fn call(&mut self, name: String) -> Self::Future {
        // TODO: решите задачу 1
        todo!("решите задачу 1")
    }
}

/// Задача 2. Слой журнала со счётчиком вызовов.
#[derive(Debug)]
pub struct LogService<S> {
    /// Обёрнутая служба.
    pub inner: S,
    /// Цель журнала.
    pub target: &'static str,
    /// Сколько запросов прошло через обёртку.
    pub calls: usize,
}

impl<S> Service<String> for LogService<S>
where
    S: Service<String>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }

    fn call(&mut self, request: String) -> Self::Future {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }
}

/// Задача 2. Конфигурация слоя журнала.
#[derive(Debug)]
pub struct LogLayer {
    /// Цель журнала для всех обёрток слоя.
    pub target: &'static str,
}

impl<S> Layer<S> for LogLayer {
    type Service = LogService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        // TODO: решите задачу 2
        todo!("решите задачу 2")
    }
}

impl<S> LogService<S> {
    /// Сколько вызовов прошло через обёртку.
    pub fn calls(&self) -> usize {
        self.calls
    }
}

/// Ошибка таймаута (задача 3).
#[derive(Debug)]
pub struct Expired;

impl std::fmt::Display for Expired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "истёк таймаут")
    }
}

impl std::error::Error for Expired {}

/// Задача 3. Таймаут над внутренней службой.
#[derive(Debug)]
pub struct Timeout<S> {
    /// Обёрнутая служба.
    pub inner: S,
    /// Срок ответа.
    pub timeout: Duration,
}

impl<S> Service<String> for Timeout<S>
where
    S: Service<String, Response = String, Error = Infallible>,
    S::Future: 'static,
{
    type Response = S::Response;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<String, Self::Error>>>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        // TODO: решите задачу 3
        todo!("решите задачу 3")
    }

    fn call(&mut self, request: String) -> Self::Future {
        // TODO: решите задачу 3
        todo!("решите задачу 3")
    }
}

/// Задача 4. Лимит без окна.
#[derive(Debug)]
pub struct RateLimit<S> {
    /// Обёрнутая служба.
    pub inner: S,
    /// Исходный бюджет.
    pub budget: u32,
    /// Остаток бюджета.
    pub left: u32,
}

impl<S> Service<String> for RateLimit<S>
where
    S: Service<String, Response = String, Error = Infallible>,
    S::Future: 'static,
{
    type Response = String;
    type Error = RateLimitError;
    type Future = Pin<Box<dyn Future<Output = Result<String, RateLimitError>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), RateLimitError>> {
        // TODO: решите задачу 4
        todo!("решите задачу 4")
    }

    fn call(&mut self, request: String) -> Self::Future {
        // TODO: решите задачу 4
        todo!("решите задачу 4")
    }
}

/// Ошибки лимита (задача 4).
#[derive(Debug, PartialEq)]
pub enum RateLimitError {
    /// Бюджет кончился.
    Limited,
}

/// Задача 5 со звёздочкой. Лимит с окном восстановления.
#[derive(Debug)]
pub struct WindowLimit<S> {
    /// Обёрнутая служба.
    pub inner: S,
    /// Исходный бюджет.
    pub budget: u32,
    /// Остаток бюджета.
    pub left: u32,
    /// Длина окна.
    pub window: Duration,
    /// Момент открытия текущего окна.
    pub opened: std::time::Instant,
}

impl<S> Service<String> for WindowLimit<S>
where
    S: Service<String, Response = String, Error = Infallible>,
    S::Future: 'static,
{
    type Response = String;
    type Error = RateLimitError;
    type Future = Pin<Box<dyn Future<Output = Result<String, RateLimitError>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), RateLimitError>> {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }

    fn call(&mut self, request: String) -> Self::Future {
        // TODO: решите задачу 5
        todo!("решите задачу 5")
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_05_tests.rs"]
mod tests;
