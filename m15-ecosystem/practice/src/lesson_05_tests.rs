//! Тесты к задачам урока 15.5.

use std::time::Duration;

use reqwest::{Method, StatusCode};

use super::*;

#[test]
fn describe_names_the_class_of_a_status_code() {
    assert_eq!(describe(StatusCode::OK), "успех");
    assert_eq!(describe(StatusCode::NOT_FOUND), "ошибка клиента");
    assert_eq!(describe(StatusCode::SERVICE_UNAVAILABLE), "ошибка сервера");
}

#[test]
fn describe_knows_informational_and_redirection_codes() {
    assert_eq!(describe(StatusCode::CONTINUE), "информационный");
    assert_eq!(describe(StatusCode::MOVED_PERMANENTLY), "перенаправление");
}

#[test]
fn describe_reports_unknown_classes() {
    let status = StatusCode::from_u16(600).expect("код 600 допустим");

    assert_eq!(describe(status), "неизвестно");
}

#[test]
fn retry_after_reads_seconds() {
    assert_eq!(retry_after(Some("120")), Some(Duration::from_secs(120)));
    assert_eq!(retry_after(Some("0")), Some(Duration::ZERO));
}

#[test]
fn retry_after_rejects_everything_but_a_whole_number() {
    assert_eq!(retry_after(Some("soon")), None);
    assert_eq!(retry_after(Some("-5")), None);
    assert_eq!(retry_after(Some("1.5")), None);
    assert_eq!(retry_after(None), None);
}

#[test]
fn should_retry_repeats_idempotent_requests_after_a_transport_failure() {
    assert!(should_retry(&Method::GET, None));
    assert!(should_retry(&Method::DELETE, None));
    assert!(!should_retry(&Method::POST, None));
    assert!(!should_retry(&Method::PATCH, None));
}

#[test]
fn should_retry_repeats_only_transient_statuses() {
    assert!(should_retry(&Method::GET, Some(StatusCode::TOO_MANY_REQUESTS)));
    assert!(should_retry(&Method::GET, Some(StatusCode::BAD_GATEWAY)));
    assert!(should_retry(&Method::GET, Some(StatusCode::SERVICE_UNAVAILABLE)));
    assert!(should_retry(&Method::GET, Some(StatusCode::GATEWAY_TIMEOUT)));
    assert!(!should_retry(&Method::GET, Some(StatusCode::NOT_FOUND)));
}

#[test]
fn should_retry_refuses_post_and_permanent_errors() {
    assert!(!should_retry(&Method::POST, Some(StatusCode::SERVICE_UNAVAILABLE)));
    assert!(!should_retry(&Method::PUT, Some(StatusCode::INTERNAL_SERVER_ERROR)));
}

#[test]
fn backoff_doubles_and_caps_the_pause() {
    assert_eq!(backoff(0, Duration::ZERO), Duration::from_millis(200));
    assert_eq!(backoff(2, Duration::ZERO), Duration::from_millis(800));
    assert_eq!(backoff(10, Duration::ZERO), Duration::from_secs(5));
}

#[test]
fn backoff_adds_the_jitter() {
    let pause = backoff(0, Duration::from_millis(50));

    assert_eq!(pause, Duration::from_millis(250));
}

#[test]
fn retry_plan_stops_at_the_first_success() {
    let outcomes = [Err(()), Err(()), Ok(StatusCode::OK)];

    assert_eq!(
        retry_plan(&outcomes, &Method::GET),
        [Duration::from_millis(200), Duration::from_millis(400)]
    );
}

#[test]
fn retry_plan_limits_the_number_of_retries() {
    let outcomes = [Err(()); 5];
    let expected = [
        Duration::from_millis(200),
        Duration::from_millis(400),
        Duration::from_millis(800),
    ];

    assert_eq!(retry_plan(&outcomes, &Method::GET), expected);
}

#[test]
fn retry_plan_is_empty_for_post() {
    let outcomes = [Err(())];

    assert!(retry_plan(&outcomes, &Method::POST).is_empty());
}

#[test]
fn retry_plan_is_empty_when_the_first_answer_is_final() {
    let outcomes = [Ok(StatusCode::NOT_FOUND), Err(())];

    assert!(retry_plan(&outcomes, &Method::GET).is_empty());
}

#[test]
fn retry_plan_repeats_a_transient_status_once() {
    let outcomes = [
        Err(()),
        Ok(StatusCode::SERVICE_UNAVAILABLE),
        Ok(StatusCode::OK),
    ];

    assert_eq!(
        retry_plan(&outcomes, &Method::GET),
        [Duration::from_millis(200), Duration::from_millis(400)]
    );
}
