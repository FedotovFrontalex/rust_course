# Проект модуля 16. «Мини-фреймворк и приложение»

**Модуль:** 16. Веб изнутри · **Проект**  
**Предыдущий урок:** [16.8. Производительность и устойчивость](08-performance.md) · **Дальше:** [Экзамен по модулю 16](exam.md)

## Постановка

Восемь уроков собирались к этому: протокол и сервер руками (16.1–16.2), реактор (16.3), `http` и `hyper` (16.4), типажи Tower (16.5), маршрутизатор (16.6), TLS и путь запроса (16.7), измерения и устойчивость (16.8). Пора свести их в один проект: маленький, но настоящий веб-фреймворк и приложение на нём.

```text
minifw
|-- src
|   |-- lib.rs         корень библиотеки: что видно снаружи
|   |-- body.rs        тело в `Box` и ответ с текстом
|   |-- pattern.rs     шаблоны путей и параметры
|   |-- router.rs      маршрутизатор: служба с тремя исходами
|   |-- middleware.rs  слои: журнал со счётчиком и таймаут
|   `-- main.rs        приложение: счётчик, эхо, потоковый отчёт
`-- tests
    `-- minifw.rs      интеграционные тесты без сети
```

Проект собирает приёмы всего модуля:

- типы `Request` и `Response` и тела-параметры (урок 16.4);
- типаж `Service` с договором готовности и слой `Layer` (урок 16.5);
- маршрутизация по шаблонам с параметрами через расширения (урок 16.6);
- ограниченные каналы и потоковые тела (урок 16.8).

Главная идея проекта: **одна служба — много тел.** Маршрутизатор обобщён по телу запроса: в сети он получает `Request<Incoming>` от `hyper`, в тестах — `Request<Full<Bytes>>`, собранный руками. Логика одна, а сеть в тестах не нужна — отсюда и скорость, и устойчивость к сбоям соединений, которых в тестах просто нет.

## Что понадобится

- Крейты `hyper` (возможности `http1`, `server`), `hyper-util` (возможность `tokio`), `http-body-util`, `http-body` и `bytes` — движок и типы сообщений (урок 16.4).
- Крейт `tower-service` — типаж `Service` (урок 16.5); слой `Layer` приходит из `tower-layer` в сборке `hyper-util`? Нет: типаж `Layer` нужен отдельным крейтом `tower-layer`.
- Крейты `tokio` (возможности `macros`, `rt-multi-thread`, `time`) и `tokio-stream` — рантайм, время и обёртка `ReceiverStream` (уроки 16.4 и 16.8).

Версии сверены с crates.io: `http` 1.6.0, `http-body` 1, `http-body-util` 0.1.5, `hyper` 1.13.1, `hyper-util` 0.1.22, `tower-layer` 0.3.3, `tower-service` 0.3.3, `tokio` 1, `tokio-stream` 0.1, `bytes` 1.12.2. Крейту нужен Rust 1.85 или новее — его требует `hyper-util`.

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте крейт командой `cargo new minifw` и добавляйте файлы по этапам. После каждого этапа запускайте `cargo test`: тесты появятся на шестом этапе, а до него сборку проверяет `cargo check`.

## Этап 1. Манифест

Библиотека отделяется от программы: `src/lib.rs` — каркас, `src/main.rs` — приложение. Крейту `hyper` нужны возможности `http1` и `server`; `hyper-util` — `tokio`. Таблица линтов требует у открытых функций разделы `# Errors` и `# Panics` (урок 10.6).

**Файл `Cargo.toml`**

```toml
[package]
name = "minifw"
version = "0.1.0"
edition = "2024"

[dependencies]
http-body = "1"
http-body-util = "0.1"
hyper = { version = "1", features = ["http1", "server"] }
hyper-util = { version = "0.1", features = ["tokio"] }
tower-service = "0.3"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
tokio-stream = "0.1"
bytes = "1"

[dev-dependencies]
http = "1"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

## Этап 2. Тела и шаблоны

Два маленьких модуля, на которых держится остальное: тело в `Box` и разбор шаблонов.

**Файл `src/body.rs`**

```rust,ignore
//! Тела ответов: один тип для всего приложения.

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Response, StatusCode};

/// Тело в `Box`: поток и память сводятся к одному типу.
pub type BoxBody = http_body_util::combinators::BoxBody<Bytes, Infallible>;

/// Ошибки обработчиков: их не бывает — сбои превращаются в ответы.
pub type Infallible = std::convert::Infallible;

/// Ответ с текстом и данным статусом.
pub fn text_response(status: StatusCode, text: &str) -> Response<BoxBody> {
    let mut response = Response::new(Full::from(String::from(text)).boxed());
    *response.status_mut() = status;
    response
}
```

Разберите по строкам:

- `BoxBody` — тело за `Box`: `Full` из урока 16.4 и `StreamBody` из урока 16.8 сводятся к одному типу, и служба получает один ответ для всех обработчиков;
- `Infallible` — обещание «ошибки не бывает»: сбои превращаются в ответы с кодами, движку разматывать нечего;
- `text_response` — тот же помощник из урока 16.4: статус меняется у готового ответа.

**Файл `src/pattern.rs`**

```rust,ignore
//! Шаблоны путей и параметры.

/// Параметры пути: пары «имя, значение» из кусков с двоеточием.
pub type Params = Vec<(String, String)>;

/// Шаблон и путь совпадают по кускам; кусок с двоеточием — любой.
pub fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(part, real)| part.starts_with(':') || part == real)
}

/// Параметры пути: куски шаблона с двоеточием собирают пары «имя, значение».
pub fn extract_params(pattern: &str, path: &str) -> Option<Params> {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    if pattern.len() != path.len() {
        return None;
    }
    let mut params = Vec::new();
    for (part, real) in pattern.iter().zip(&path) {
        if let Some(name) = part.strip_prefix(':') {
            params.push((String::from(*name), String::from(*real)));
        } else if part != real {
            return None;
        }
    }
    Some(params)
}
```

Добавьте в `src/lib.rs` строки `pub mod body;` и `pub mod pattern;`.

Разберите по строкам:

- `matches` — сравнение по кускам между слешами; кусок шаблона с двоеточием согласен на любой текст;
- `extract_params` — то же сравнение, но куски с двоеточием собирают пары «имя, значение»;
- `Params` — тип-псевдоним: расширения запроса хранят значения по типу, и одно имя на два модуля экономит согласований.

## Этап 3. Маршрутизатор

Сердце фреймворка: служба, которая по методу и пути выбирает обработчик, вставляет параметры в расширения и отвечает `404` или `405`.

**Файл `src/router.rs`**

```rust,ignore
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

/// Обработчик: замыкание в `Box`, маршрутизатору всё равно, что внутри.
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
```

Добавьте в `src/lib.rs` строку `pub mod router;`.

Разберите по строкам:

- `Router<B>` — обобщение по телу запроса: `Router<Incoming>` в сети, `Router<Full<Bytes>>` в тестах; логика одна;
- `Handler<B>` — замыкание в `Box`: маршрутизатор не знает, что делает обработчик;
- `Router` клонируется дёшево — маршруты за общим `Arc`: на каждое соединение своя копия указателя (урок 16.6);
- `route_handler` — три исхода: обработчик с параметрами, чужой метод, нет пути; ошибки — `RouteError`;
- реализация `Service` ограничением `B: http_body::Body<Data = Bytes>` — тело должно давать байты и быть `Send`: этим условиям отвечают и `Incoming`, и `Full<Bytes>`;
- `call` копирует метод и путь, ищет обработчик и уже в будущем вставляет параметры через `extensions_mut()`;
- `404` и `405` собираются тем же `text_response`: ошибки — это ответы.

## Этап 4. Слои

Промежуточное ПО из урока 16.5, переведённое на типы проекта: журнал со счётчиком и таймаут. Оба слоя обобщены по телу запроса так же, как маршрутизатор.

**Файл `src/middleware.rs`**

```rust,ignore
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
```

Добавьте в `src/lib.rs` строку `pub mod middleware;`.

Разберите по строкам:

- `LogService<S>` — прозрачная обёртка: связанные типы от внутренней службы, `poll_ready` передаёт готовность дальше, `call` печатает и вызывает;
- `LogLayer<B>` — фабрика; тело — параметр типа с `PhantomData`, поэтому один и тот же слой работает и для сети, и для тестов, не смешивая реализации;
- `Clone` для `LogService` — ручной, с копией счётчика: счётчик у каждой копии свой, потому что копия живёт на одном соединении;
- `Timeout<S, B>` — гонка `select!` из урока 16.5: ответ против `sleep`; ошибка обёртки — `Box<dyn Error + Send + Sync>`, где живёт `Expired`;
- `map_err(Into::into)` в `poll_ready` — занятость внутренней службы доходит до вызывающего, а её тип конвертируется в `Box`.

## Этап 5. Корень и приложение

Корень собирает модули и переэкспортирует главное — пользователю каркаса не нужно знать, в каком модуле что лежит.

**Файл `src/lib.rs`**

```rust,ignore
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
```

Приложение — четыре маршрута: главная, приветствие со счётчиком посещений, эхо с пределом тела и потоковый отчёт.

**Файл `src/main.rs`**

```rust,ignore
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
```

Разберите по строкам:

- `hello(state)` — фабрика из урока 16.6: состояние уезжает в замыкание с копией `Arc`, параметры достаются из расширений;
- `fetch_add` возвращает старое значение, поэтому к нему прибавляют единицу — «ты первый» начинается с единицы;
- `echo` — ограничитель `Limited` из урока 16.8 вокруг тела запроса: больше килобайта — ответ `413`, а не память без дна;
- `report` — потоковое тело из урока 16.8: канал на четыре куска, `ReceiverStream`, кадры и `Box`; память отчёта не зависит от его длины;
- `main` собирает маршруты, слой журнала и служебный мост: на каждое соединение — копия маршрутизатора и обёртки;
- `service.clone()` на каждый запрос — договор из документации `Service`: копия может быть не готова, наши службы всегда готовы;
- TLS из урока 16.7 добавляется одной обёрткой: `TlsAcceptor::accept(сокет)` вместо прямого чтения сокета, дальше тот же маршрут.

## Этап 6. Тесты

Тесты собирают запросы руками — тело `Full<Bytes>` в памяти — и вызывают службы напрямую. Сеть не открывается.

**Файл `tests/minifw.rs`**

```rust,ignore
//! Интеграционные тесты мини-фреймворка: маршруты, слои и ошибки —
//! без сети. Тело запроса — `Full<Bytes>` в памяти; маршрутизатор
//! обобщён по телу, поэтому служба работает и в тестах.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use http::Method;
use http_body_util::BodyExt;
use http_body_util::Full;
use hyper::{Request, StatusCode};
use minifw::{text_response, Params, Router};
use tower_service::Service;

/// Заглушка рантайма: наши службы всегда готовы, проверяем договор.
fn assert_ready<S, E>(service: &mut S)
where
    S: Service<Request<Full<Bytes>>, Error = E>,
{
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    assert!(matches!(service.poll_ready(&mut cx), Poll::Ready(Ok(()))));
}

fn noop_waker() -> std::task::Waker {
    use std::task::Wake;
    struct Noop;
    impl Wake for Noop {
        fn wake(self: std::sync::Arc<Self>) {}
    }
    std::sync::Arc::new(Noop).into()
}

fn get(path: &str) -> Request<Full<Bytes>> {
    Request::builder()
        .method(Method::GET)
        .uri(path)
        .body(Full::new(Bytes::new()))
        .expect("запрос собран")
}

fn post(path: &str, body: &str) -> Request<Full<Bytes>> {
    Request::builder()
        .method(Method::POST)
        .uri(path)
        .body(Full::new(Bytes::from(String::from(body))))
        .expect("запрос собран")
}

/// Читает тело ответа целиком как текст.
async fn body_text(body: minifw::BoxBody) -> String {
    let collected = BodyExt::collect(body).await.expect("тело собрано");
    String::from_utf8_lossy(&collected.to_bytes()).into_owned()
}

fn hello_handler() -> minifw::Handler<Full<Bytes>> {
    Arc::new(|req| {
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
            Ok(text_response(StatusCode::OK, &format!("привет, {who}!")))
        })
    })
}

#[tokio::test]
async fn router_routes_and_hands_out_params() {
    let mut router = Router::new().route(Method::GET, "/hello/:name", hello_handler());
    assert_ready(&mut router);

    let response = router.call(get("/hello/anna")).await.expect("нет ошибки");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response.into_body()).await, "привет, anna!");
}

#[tokio::test]
async fn router_reports_wrong_methods_and_missing_paths() {
    let mut router = Router::new().route(Method::GET, "/hello/:name", hello_handler());
    assert_ready(&mut router);

    let response = router.call(post("/hello/anna", "")).await.expect("нет ошибки");
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

    let response = router.call(get("/нет")).await.expect("нет ошибки");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn route_error_distinguishes_the_two_failures() {
    let router = Router::new().route(Method::GET, "/echo", hello_handler());
    assert_eq!(
        router.route_handler(&Method::DELETE, "/echo"),
        Err(minifw::RouteError::WrongMethod)
    );
    assert_eq!(
        router.route_handler(&Method::GET, "/нет"),
        Err(RouteError::NotFound)
    );
}

#[tokio::test]
async fn state_is_shared_between_requests() {
    fn visits_handler(state: Arc<AtomicUsize>) -> minifw::Handler<Full<Bytes>> {
        Arc::new(move |_| {
            let state = Arc::clone(&state);
            Box::pin(async move {
                let total = state.fetch_add(1, Ordering::Relaxed) + 1;
                Ok(text_response(StatusCode::OK, &format!("{total}")))
            })
        })
    }

    let state = Arc::new(AtomicUsize::new(0));
    let mut router = Router::new().route(Method::GET, "/n", visits_handler(state));
    assert_ready(&mut router);

    let first = router.call(get("/n")).await.expect("нет ошибки");
    let second = router.call(get("/n")).await.expect("нет ошибки");
    assert_eq!(body_text(first.into_body()).await, "1");
    assert_eq!(body_text(second.into_body()).await, "2");
}

#[tokio::test]
async fn log_layer_counts_the_calls() {
    let mut service = minifw::LogLayer::<Full<Bytes>>::new("журнал").layer(
        Router::new().route(Method::GET, "/", hello_handler()),
    );
    assert_ready(&mut service);

    let response = service.call(get("/")).await.expect("нет ошибки");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(service.calls(), 1);
}

/// Служба-заглушка, которая спит перед ответом.
struct Slow;

impl Service<Request<Full<Bytes>>> for Slow {
    type Response = minifw::BoxBody;
    type Error = Infallible;
    type Future = Pin<
        Box<dyn Future<Output = Result<minifw::BoxBody, Infallible>> + Send>,
    >;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Request<Full<Bytes>>) -> Self::Future {
        Box::pin(async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok(text_response(StatusCode::OK, "медленно"))
        })
    }
}

#[tokio::test]
async fn timeout_expires_and_passes() {
    let mut slow = minifw::Timeout::<Slow, Full<Bytes>>::new(Slow, Duration::from_millis(50));
    assert_ready(&mut slow);
    let error = slow.call(get("/")).await.expect_err("срок истёк");
    assert!(error.downcast_ref::<minifw::Expired>().is_some(), "{error}");

    let mut fast = minifw::Timeout::<Slow, Full<Bytes>>::new(Slow, Duration::from_millis(1_000));
    assert_ready(&mut fast);
    let response = fast.call(get("/")).await.expect("срок не истёк");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response.into_body()).await, "медленно");
}
```

Разберите по строкам:

- `get` и `post` — конструкторы запросов: `Request::builder()` из урока 16.4;
- `assert_ready` — проверка договора из урока 16.5: перед `call` вызывающий обязан убедиться в готовности; обобщение по ошибке позволяет проверить и таймаут, у которого ошибка в `Box`;
- `noop_waker` — уведомитель из `std::task::Wake`: вызовы `wake` никуда не идут, тесту они не нужны;
- `body_text` — `BodyExt::collect` из урока 16.4, тело целиком как текст;
- `hello_handler` возвращает `Handler<Full<Bytes>>` — маршрутизатор в тесте получает тип тела из него;
- `state_is_shared_between_requests` — два вызова одного маршрутизатора: счётчик растёт, состояние общее;
- `log_layer_counts_the_calls` — слой над маршрутизатором; счётчик `calls()` проверяется после вызова;
- `timeout_expires_and_passes` — служба-заглушка `Slow` спит двести миллисекунд: таймаут в пятьдесят даёт `Expired`, таймаут в секунду — ответ.

## Этап 7. Прогон

```console
$ cargo run
приложение слушает 127.0.0.1:7878
[журнал] GET /
[журнал] GET /hello/anna
[журнал] GET /hello/oleg
[журнал] POST /echo
```

```console
$ curl http://127.0.0.1:7878/
это главная страница
$ curl http://127.0.0.1:7878/hello/anna
привет, anna! ты 1-й
$ curl http://127.0.0.1:7878/hello/oleg
привет, oleg! ты 2-й
$ curl --data "заметка" http://127.0.0.1:7878/echo
получено заметка
$ curl -N http://127.0.0.1:7878/report
кусок 0
кусок 1
кусок 2
кусок 3
кусок 4
$ curl -X DELETE http://127.0.0.1:7878/hello/anna
метод для этого пути не разрешён
```

Строки журнала — работа слоя: одна на соединение не нужно, запрос печатается до обработчика. В PowerShell код выхода возвращает `$LASTEXITCODE`.

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo run &
$ hey -z 10s -c 50 http://127.0.0.1:7878/hello/anna
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а нагрузка печатает отчёт со скоростью и перцентилями. Проверьте руками:

- маршруты: `/hello/oleg` после `/hello/anna` печатает «ты 2-й» — состояние общее;
- эхо: тело из двух килобайт даёт `413 Payload Too Large`;
- чужой метод: `DELETE /hello/anna` даёт `405`, а не `404`;
- поток: `curl -N http://127.0.0.1:7878/report` печатает куски по мере прихода;
- журнал: строка появляется до ответа, счётчик `calls()` в тесте растёт.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из четырёх модулей, приложение и восемь интеграционных тестов. Тесты не открывают сеть: тело запроса собирается в памяти, служба вызывается напрямую. Тот же маршрутизатор в `main` работает на `Request<Incoming>` — обобщение по телу делает тесты возможными, а сеть не меняет.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Типажи | [`Service`](https://docs.rs/tower-service/latest/tower_service/trait.Service.html) · [`Layer`](https://docs.rs/tower-layer/latest/tower_layer/trait.Layer.html) |
| Типы сообщений | [`Request`](https://docs.rs/http/latest/http/request/struct.Request.html) · [`Extensions`](https://docs.rs/http/latest/http/struct.Extensions.html) · [`StatusCode`](https://docs.rs/http/latest/http/status/struct.StatusCode.html) |
| Тела | [`Full`](https://docs.rs/http-body-util/latest/http_body_util/struct.Full.html) · [`Limited`](https://docs.rs/http-body-util/latest/http_body_util/struct.Limited.html) · [`StreamBody`](https://docs.rs/http-body-util/latest/http_body_util/struct.StreamBody.html) · [`BoxBody`](https://docs.rs/http-body-util/latest/http_body_util/combinators/struct.BoxBody.html) |
| Движок и мост | [`http1::Builder`](https://docs.rs/hyper/latest/hyper/server/conn/http1/struct.Builder.html) · [`TokioIo`](https://docs.rs/hyper-util/latest/hyper_util/rt/tokio/struct.TokioIo.html) |
| Состояние и очереди | [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html) · [`AtomicUsize`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicUsize.html) · [`mpsc::channel`](https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.channel.html) |
| Готовый фреймворк | [`axum`](https://docs.rs/axum/latest/axum/) |

## Задания для самостоятельного расширения

1. **Таймаут на соединении.** Оберните каждую службу в `Timeout` из проекта: пять секунд на запрос. Подсказка: слой над `Router` — `LogLayer` внутри `Timeout`, или наоборот; подумайте, что правильнее печатать в журнал.
2. **Лимит частоты.** Добавьте слой из урока 16.5 с бюджетом на окно: за перебор — ответ `429 Too Many Requests` с заголовком `Retry-After` (урок 15.5).
3. **Заголовки ответа.** Дайте `text_response` параметр для заголовков и поставьте `Content-Type: text/plain; charset=utf-8` всем текстовым ответам.
4. **Разбор запросов.** Добавьте маршрут `POST /sum` с телом JSON-массива чисел; для разбора возьмите `serde_json` из урока 15.1, а ошибка разбора пусть даёт `400`.
5. **Graceful shutdown.** Остановите сервер по Ctrl+C с ожиданием текущих соединений: токен отмены из урока 12.9 и `tokio::select!` на `accept` и сигнал.
6. **TLS.** Заверните приложение в HTTPS из урока 16.7: сертификаты из файлов, рукопожатие с таймаутом, ALPN с выбором между `http1::Builder` и `http2::Builder`.
