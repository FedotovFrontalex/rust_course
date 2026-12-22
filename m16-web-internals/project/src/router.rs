//! Маршрутизатор: служба, выбирающая обработчик по методу и пути.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use bytes::Bytes;
use hyper::body::Incoming;
use hyper::{Method, Request, Response, StatusCode};
use tower_service::Service;

use crate::body::{text_response, BoxBody};
use crate::pattern::{extract_params, Params};

/// Будущее обработчика: ответ или отказ — всегда.
pub type BoxFuture<B> =
    Pin<Box<dyn Future<Output = Result<Response<BoxBody>, Infallible>> + Send>>;

/// Обработчик: замыкание в коробке, маршрутизатору всё равно, что внутри.
pub type Handler<B> = Arc<dyn Fn(Request<B>) -> BoxFuture<B> + Send + Sync>;

/// Почему маршрутизатор не нашёл обработчик.
#[derive(Debug, PartialEq)]
pub enum RouteError {
    /// Путь есть, метод чужой.
    WrongMethod,
    /// Пути нет.
    NotFound,
}

struct Route<B> {
    method: Method,
    pattern: String,
    handler: Handler<B>,
}

/// Маршрутизатор — служба; тело запроса — параметр типа, поэтому
/// одна реализация работает и в сети (`Incoming`), и в тестах (`Full`).
#[derive(Clone)]
pub struct Router<B = Incoming> {
    routes: Arc<Vec<Route<B>>>,
}

impl<B> Router<B> {
    /// Пустой маршрутизатор.
    pub fn new() -> Self {
        Router {
            routes: Arc::new(Vec::new()),
        }
    }

    /// Добавляет маршрут; копия маршрутизатора — копия указателя.
    pub fn route(mut self, method: Method, pattern: &str, handler: Handler<B>) -> Self {
        let mut routes = self.routes.as_ref().clone();
        routes.push(Route {
            method,
            pattern: String::from(pattern),
            handler,
        });
        self.routes = Arc::new(routes);
        self
    }

    /// Обработчик с параметрами; `Err` — два исхода без маршрута.
    pub fn route_handler(
        &self,
        method: &Method,
        path: &str,
    ) -> Result<(Handler<B>, Params), RouteError> {
        let mut wrong_method = false;
        for route in &self.routes {
            let Some(params) = extract_params(&route.pattern, path) else {
                continue;
            };
            if route.method == *method {
                return Ok((Arc::clone(&route.handler), params));
            }
            wrong_method = true;
        }
        if wrong_method {
            Err(RouteError::WrongMethod)
        } else {
            Err(RouteError::NotFound)
        }
    }
}

impl<B> Default for Router<B> {
    fn default() -> Self {
        Self::new()
    }
}

impl<B> Service<Request<B>> for Router<B>
where
    B: http_body::Body<Data = Bytes> + Send + 'static,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    type Response = Response<BoxBody>;
    type Error = Infallible;
    type Future = BoxFuture<B>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, mut req: Request<B>) -> Self::Future {
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        let decision = self.route_handler(&method, &path);
        Box::pin(async move {
            match decision {
                Ok((handler, params)) => {
                    req.extensions_mut().insert(params);
                    handler(req).await
                }
                Err(RouteError::WrongMethod) => Ok(text_response(
                    StatusCode::METHOD_NOT_ALLOWED,
                    "метод для этого пути не разрешён",
                )),
                Err(RouteError::NotFound) => {
                    Ok(text_response(StatusCode::NOT_FOUND, "такого пути нет"))
                }
            }
        })
    }
}
