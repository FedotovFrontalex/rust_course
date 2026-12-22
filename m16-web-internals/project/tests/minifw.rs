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
