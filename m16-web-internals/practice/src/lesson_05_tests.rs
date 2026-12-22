//! Тесты к задачам урока 16.5.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tower_layer::Layer;
use tower_service::Service;

use super::*;

/// Служба-заглушка для таймаутов: спит заданное время перед ответом.
struct Slow {
    delay: Duration,
    text: String,
}

impl Service<String> for Slow {
    type Response = String;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<String, Infallible>>>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: String) -> Self::Future {
        let delay = self.delay;
        let text = self.text.clone();
        Box::pin(async move {
            tokio::time::sleep(delay).await;
            Ok(text)
        })
    }
}

fn hello() -> Hello {
    Hello {
        prefix: String::from("Привет, "),
    }
}

#[tokio::test]
async fn hello_greets_by_name() {
    let mut service = hello();
    let answer = service
        .call(String::from("Анна"))
        .await
        .expect("ошибки не бывает");
    assert_eq!(answer, "Привет, Анна!");
}

#[tokio::test]
async fn hello_answers_twice() {
    let mut service = hello();
    let first = service
        .call(String::from("Олег"))
        .await
        .expect("ошибки не бывает");
    let second = service
        .call(String::from("Анна"))
        .await
        .expect("ошибки не бывает");
    assert_eq!(first, "Привет, Олег!");
    assert_eq!(second, "Привет, Анна!");
}

#[tokio::test]
async fn log_layer_counts_the_calls() {
    let mut service = LogLayer { target: "журнал" }.layer(hello());
    service.call(String::from("Анна")).await.expect("ошибки не бывает");
    service.call(String::from("Олег")).await.expect("ошибки не бывает");
    assert_eq!(service.calls(), 2);
}

#[tokio::test]
async fn log_layer_passes_the_answer_through() {
    let mut service = LogLayer { target: "журнал" }.layer(hello());
    let answer = service
        .call(String::from("Анна"))
        .await
        .expect("ошибки не бывает");
    assert_eq!(answer, "Привет, Анна!");
    assert_eq!(service.target, "журнал");
}

#[tokio::test]
async fn timeout_expires_for_a_slow_service() {
    let mut service = Timeout {
        inner: Slow {
            delay: Duration::from_millis(200),
            text: String::from("медленно"),
        },
        timeout: Duration::from_millis(50),
    };
    let error = service.call(String::from("раз")).await.expect_err("срок истёк");
    assert!(error.downcast_ref::<Expired>().is_some(), "{error}");
}

#[tokio::test]
async fn timeout_passes_a_fast_answer() {
    let mut service = Timeout {
        inner: Slow {
            delay: Duration::from_millis(10),
            text: String::from("быстро"),
        },
        timeout: Duration::from_millis(1_000),
    };
    let answer = service
        .call(String::from("два"))
        .await
        .expect("срок не истёк");
    assert_eq!(answer, "быстро");
}

#[tokio::test]
async fn rate_limit_spends_the_budget() {
    let mut service = RateLimit {
        inner: hello(),
        budget: 2,
        left: 2,
    };
    service.call(String::from("раз")).await.expect("бюджет есть");
    service.call(String::from("два")).await.expect("бюджет есть");
    let error = service.call(String::from("три")).await.expect_err("бюджет кончился");
    assert_eq!(error, RateLimitError::Limited);
    assert_eq!(service.left, 0);
}

#[tokio::test]
async fn window_limit_restores_the_budget() {
    let mut service = WindowLimit {
        inner: hello(),
        budget: 2,
        left: 2,
        window: Duration::from_millis(100),
        opened: std::time::Instant::now(),
    };
    service.call(String::from("раз")).await.expect("бюджет есть");
    service.call(String::from("два")).await.expect("бюджет есть");
    assert!(service.call(String::from("три")).await.is_err());
    tokio::time::sleep(Duration::from_millis(150)).await;
    let answer = service
        .call(String::from("четыре"))
        .await
        .expect("окно истекло");
    assert_eq!(answer, "Привет, четыре!");
}
