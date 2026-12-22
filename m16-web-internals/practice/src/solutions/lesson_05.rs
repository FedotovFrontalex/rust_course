//! Эталонные решения задач урока 16.5. «Абстракция `Service` из Tower».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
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
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: String) -> Self::Future {
        let greeting = format!("{}{name}!", self.prefix);
        Box::pin(async move { Ok(greeting) })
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

impl<S> LogService<S> {
    /// Сколько вызовов прошло через обёртку.
    pub fn calls(&self) -> usize {
        self.calls
    }
}

impl<S> Service<String> for LogService<S>
where
    S: Service<String>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: String) -> Self::Future {
        self.calls += 1;
        println!("[{}] запрос: {request}", self.target);
        self.inner.call(request)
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
        LogService {
            inner,
            target: self.target,
            calls: 0,
        }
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
    type Response = String;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<String, Self::Error>>>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, request: String) -> Self::Future {
        let fut = self.inner.call(request);
        let timeout = tokio::time::sleep(self.timeout);
        Box::pin(async move {
            tokio::select! {
                res = fut => res.map_err(|error| error.into()),
                _ = timeout => Err(Box::new(Expired) as Box<dyn std::error::Error + Send + Sync>),
            }
        })
    }
}

/// Ошибка лимита: бюджет кончился (задача 4).
#[derive(Debug, PartialEq)]
pub enum RateLimitError {
    /// Бюджет кончился.
    Limited,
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
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: String) -> Self::Future {
        if self.left == 0 {
            return Box::pin(async { Err(RateLimitError::Limited) });
        }
        self.left -= 1;
        let fut = self.inner.call(request);
        Box::pin(async move {
            match fut.await {
                Ok(answer) => Ok(answer),
                Err(error) => match error {},
            }
        })
    }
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
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: String) -> Self::Future {
        if self.opened.elapsed() >= self.window {
            self.left = self.budget;
            self.opened = std::time::Instant::now();
        }
        if self.left == 0 {
            return Box::pin(async { Err(RateLimitError::Limited) });
        }
        self.left -= 1;
        let fut = self.inner.call(request);
        Box::pin(async move {
            match fut.await {
                Ok(answer) => Ok(answer),
                Err(error) => match error {},
            }
        })
    }
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
