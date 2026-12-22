//! Приложение на мини-фреймворке: счётчик посещений, эхо с пределом
//! тела и потоковый отчёт.
//!
//! Запуск: `cargo run`, затем в другом терминале:
//! `curl http://127.0.0.1:7878/hello/anna`,
//! `curl --data "заметка" http://127.0.0.1:7878/echo`,
//! `curl -N http://127.0.0.1:7878/report`.

use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Limited, StreamBody};
use hyper::body::{Frame, Incoming};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use minifw::{text_response, BoxBody, LogLayer, Params, Router};
use tokio::net::TcpListener as TokioListener;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

struct Visits {
    count: AtomicUsize,
}

/// Фабрика обработчика: состояние уезжает в замыкание с копией `Arc`.
fn hello(state: Arc<Visits>) -> minifw::Handler {
    Arc::new(move |req| {
        let state = Arc::clone(&state);
        Box::pin(async move {
            let params: Params = req
                .extensions()
                .get::<Params>()
                .cloned()
                .unwrap_or_default();
            let who = params
                .iter()
                .find(|(name, _)| name == "name")
                .map(|(_, value)| value.clone())
                .unwrap_or_default();
            let total = state.count.fetch_add(1, Ordering::Relaxed) + 1;
            Ok(text_response(
                StatusCode::OK,
                &format!("привет, {who}! ты {total}-й"),
            ))
        })
    })
}

fn echo(req: Request<Incoming>) -> minifw::BoxFuture {
    Box::pin(async move {
        let body = Limited::new(req.into_body(), 1024);
        match BodyExt::collect(body).await {
            Ok(collected) => {
                let text = String::from_utf8_lossy(&collected.to_bytes());
                Ok(text_response(StatusCode::OK, &format!("получено {text}")))
            }
            Err(_) => Ok(text_response(
                StatusCode::PAYLOAD_TOO_LARGE,
                "тело больше одного килобайта",
            )),
        }
    })
}

fn report(_: Request<Incoming>) -> minifw::BoxFuture {
    Box::pin(async move {
        let (sender, receiver) = mpsc::channel(4);
        tokio::spawn(async move {
            for part in 0..5u32 {
                let text = format!("кусок {part}\n");
                if sender.send(Bytes::from(text)).await.is_err() {
                    return;
                }
            }
        });
        let stream = ReceiverStream::new(receiver)
            .map(|data| Ok::<_, Infallible>(Frame::data(data)));
        Ok(Response::new(StreamBody::new(stream).boxed()))
    })
}

fn index(_: Request<Incoming>) -> minifw::BoxFuture {
    Box::pin(async { Ok(text_response(StatusCode::OK, "это главная страница")) })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(Visits {
        count: AtomicUsize::new(0),
    });
    let router = Router::new()
        .route(Method::GET, "/", Arc::new(index))
        .route(Method::GET, "/hello/:name", hello(Arc::clone(&state)))
        .route(Method::POST, "/echo", Arc::new(echo))
        .route(Method::GET, "/report", Arc::new(report));

    let listener = TokioListener::bind("127.0.0.1:7878").await?;
    println!("приложение слушает 127.0.0.1:7878");

    loop {
        let (socket, _) = listener.accept().await?;
        let io = TokioIo::new(socket);
        let service = LogLayer::new("журнал").layer(router.clone());
        tokio::task::spawn(async move {
            if let Err(error) = hyper::server::conn::http1::Builder::new()
                .serve_connection(io, service_fn(move |req| {
                    let mut service = service.clone();
                    async move { service.call(req).await }
                }))
                .await
            {
                eprintln!("ошибка соединения: {error}");
            }
        });
    }
}
