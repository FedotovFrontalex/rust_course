//! Тесты к задачам урока 16.6.

use http::Method;
use hyper::StatusCode;

use super::*;

fn lesson_routes() -> Vec<Route> {
    vec![
        Route {
            method: Method::GET,
            pattern: String::from("/"),
        },
        Route {
            method: Method::POST,
            pattern: String::from("/echo"),
        },
        Route {
            method: Method::GET,
            pattern: String::from("/hello/:name"),
        },
        Route {
            method: Method::GET,
            pattern: String::from("/div/:a/:b"),
        },
    ]
}

#[test]
fn templates_match_by_pieces() {
    assert!(matches("/", "/"));
    assert!(matches("/hello/:name", "/hello/anna"));
    assert!(matches("/div/:a/:b", "/div/20/4"));
}

#[test]
fn templates_reject_differences() {
    assert!(!matches("/hello/:name", "/hello/anna/second"));
    assert!(!matches("/users/:id", "/posts/:id"));
    assert!(!matches("/hello/:name", "/hello"));
    assert!(matches("/", "/"));
}

#[test]
fn params_come_from_colon_pieces() {
    let params = extract_params("/hello/:name", "/hello/anna").expect("совпадение");
    assert_eq!(params, vec![(String::from("name"), String::from("anna"))]);
    let both = extract_params("/div/:a/:b", "/div/20/4").expect("совпадение");
    assert_eq!(
        both,
        vec![
            (String::from("a"), String::from("20")),
            (String::from("b"), String::from("4")),
        ]
    );
}

#[test]
fn params_hide_differences() {
    assert_eq!(extract_params("/fixed/x", "/fixed/y"), None);
    assert_eq!(extract_params("/hello/:name", "/hello"), None);
    assert_eq!(extract_params("/", "/"), Some(Vec::new()));
}

#[test]
fn divide_gives_double_quotient_or_error() {
    assert_eq!(divide(20, 4), Ok(10));
    assert_eq!(divide(20, 1), Ok(40));
    assert_eq!(divide(20, 0), Err(DivideError::DivideByZero));
    assert_eq!(divide(u32::MAX, 1), Err(DivideError::TooLarge));
}

#[test]
fn divide_errors_have_statuses() {
    assert_eq!(
        status_for(&DivideError::DivideByZero),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        status_for(&DivideError::TooLarge),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[test]
fn decide_picks_the_matching_route() {
    let routes = lesson_routes();
    assert_eq!(decide(&routes, &Method::GET, "/"), Decision::Handle(0));
    assert_eq!(decide(&routes, &Method::POST, "/echo"), Decision::Handle(1));
    assert_eq!(
        decide(&routes, &Method::GET, "/hello/anna"),
        Decision::Handle(2)
    );
}

#[test]
fn decide_tells_methods_and_missing_paths_apart() {
    let routes = lesson_routes();
    assert_eq!(
        decide(&routes, &Method::DELETE, "/echo"),
        Decision::WrongMethod
    );
    assert_eq!(decide(&routes, &Method::GET, "/нет"), Decision::NotFound);
}

#[test]
fn dispatch_hands_out_the_params() {
    let routes = lesson_routes();
    let decision = dispatch(&routes, &Method::GET, "/hello/anna");
    assert_eq!(
        decision,
        Dispatch::Handle(vec![(String::from("name"), String::from("anna"))])
    );
    let decision = dispatch(&routes, &Method::POST, "/div/20/4");
    assert_eq!(decision, Dispatch::WrongMethod);
    assert_eq!(
        dispatch(&routes, &Method::GET, "/нет"),
        Dispatch::NoRoute
    );
}

#[test]
fn dispatch_reports_wrong_methods_and_missing_paths() {
    let routes = lesson_routes();
    assert_eq!(
        dispatch(&routes, &Method::DELETE, "/echo"),
        Dispatch::WrongMethod
    );
    assert_eq!(dispatch(&routes, &Method::GET, "/нет"), Dispatch::NoRoute);
}
