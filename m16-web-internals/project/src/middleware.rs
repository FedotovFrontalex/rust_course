//! Слои: журнал со счётчиком и таймаут.
//!
//! Слои обобщены по телу запроса: `LogLayer<Incoming>` для сети и
//! `LogLayer<Full<Bytes>>` для тестов — один и тот же код.

use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use hyper::body::Incoming;
use hyper::{Request, Response};
use tower_layer::Layer;
use tower_service::Service;

use crate::body::BoxBody;

/// Журнал со счётчиком вызовов вокруг службы.
pub struct LogService<S> {
    inner: S,
    target: &'static str,
    calls: usize,
}

impl<S> LogService<S> {
    /// Сколько вызовов прошло через эту копию обёртки.
    pub fn calls(&self) -> usize {
        self.calls
    }
}

impl<S> Clone for LogService<S>
where
    S: Clone,
{
    fn clone(&self) -> Self {
        LogService {
            inner: self.inner.clone(),
            target: self.target,
            calls: self.calls,
        }
    }
}

impl<B, S> Service<Request<B>> for LogService<S>
where
    B: Send + 'static,
    S: Service<Request<B>, Response = Response<BoxBody>, Error = Infallible>,
    S::Future: Send + 'static,
{
    type Response = Response<BoxBody>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Response<BoxBody>, Infallible>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<B>) -> Self::Future {
        self.calls += 1;
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        println!("[{}] {} {}", self.target, method, path);
        let fut = self.inner.call(req);
        Box::pin(async move { fut.await })
    }
}

/// Фабрика журнала; тело запроса — параметр типа.
pub struct LogLayer<B = Incoming> {
    target: &'static str,
    _body: PhantomData<B>,
}

impl<B> LogLayer<B> {
    /// Слой с целью журнала.
    pub fn new(target: &'static str) -> Self {
        LogLayer {
            target,
            _body: PhantomData,
        }
    }
}

impl<B, S> Layer<S> for LogLayer<B>
where
    B: Send + 'static,
    S: Service<Request<B>, Response = Response<BoxBody>, Error = Infallible>,
{
    type Service = LogService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        LogService {
            inner,
            target: self.target,
            calls: 0,
        }
    }
}

/// Ошибка таймаута: свой срок истёк.
#[derive(Debug)]
pub struct Expired;

impl fmt::Display for Expired {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "истёк таймаут")
    }
}

impl Error for Expired {}

/// Таймаут вокруг службы.
pub struct Timeout<S, B = Incoming> {
    inner: S,
    timeout: Duration,
    _body: PhantomData<B>,
}

impl<S, B> Timeout<S, B> {
    /// Обёртка со сроком ответа.
    pub fn new(inner: S, timeout: Duration) -> Self {
        Timeout {
            inner,
            timeout,
            _body: PhantomData,
        }
    }
}

impl<B, S> Service<Request<B>> for Timeout<S, B>
where
    B: Send + 'static,
    S: Service<Request<B>, Response = Response<BoxBody>, Error = Infallible>,
    S::Future: Send + 'static,
{
    type Response = Response<BoxBody>;
    type Error = Box<dyn Error + Send + Sync>;
    type Future =
        Pin<Box<dyn Future<Output = Result<Response<BoxBody>, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, req: Request<B>) -> Self::Future {
        let fut = self.inner.call(req);
        let timeout = tokio::time::sleep(self.timeout);
        Box::pin(async move {
            tokio::select! {
                res = fut => res.map_err(|error| error.into()),
                _ = timeout => {
                    Err(Box::new(Expired) as Box<dyn Error + Send + Sync>)
                }
            }
        })
    }
}
