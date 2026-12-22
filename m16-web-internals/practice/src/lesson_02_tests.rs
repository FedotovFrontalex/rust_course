//! Тесты к задачам урока 16.2.

use super::*;

#[test]
fn response_counts_bytes_not_characters() {
    let reply = build_response(200, "OK", "привет");
    assert!(reply.starts_with("HTTP/1.1 200 OK\r\n"), "{reply}");
    assert!(reply.contains("Content-Length: 12"), "{reply}");
    assert!(reply.contains("Connection: close"), "{reply}");
    assert!(reply.ends_with("привет"), "{reply}");
}

#[test]
fn response_carries_the_status_and_reason() {
    let reply = build_response(404, "Not Found", "нет");
    assert!(reply.contains("HTTP/1.1 404 Not Found"), "{reply}");
    assert!(reply.contains("Content-Length: 6"), "{reply}");
}

#[test]
fn route_matches_the_lesson_table() {
    assert_eq!(route("GET", "/"), (200, "это главная страница"));
    assert_eq!(route("POST", "/echo"), (200, "эхо работает"));
    assert_eq!(route("DELETE", "/echo"), (405, "echo понимает только POST"));
    assert_eq!(route("GET", "/нет"), (404, "такого пути нет"));
    assert_eq!(route("PATCH", "/"), (404, "такого пути нет"));
}

#[test]
fn parse_head_reads_the_lesson_request() {
    let head = "POST /orders HTTP/1.1\r\nHost: shop.example\r\nContent-Type: application/json";
    let parsed = parse_head(head).expect("голова корректна");
    assert_eq!(parsed.method, "POST");
    assert_eq!(parsed.target, "/orders");
    assert_eq!(parsed.version, "HTTP/1.1");
    assert_eq!(
        parsed.headers,
        vec![
            (String::from("host"), String::from("shop.example")),
            (
                String::from("content-type"),
                String::from("application/json"),
            )
        ]
    );
}

#[test]
fn parse_head_is_lenient_about_a_short_line() {
    let parsed = parse_head("GET /").expect("строка запроса короткая, но читаемая");
    assert_eq!(parsed.method, "GET");
    assert_eq!(parsed.version, "HTTP/1.1");
}

#[test]
fn parse_head_explains_broken_input() {
    assert_eq!(parse_head(""), Err(HeadError::Empty));
    assert_eq!(parse_head("GET"), Err(HeadError::TooFew));
    assert_eq!(
        parse_head("GET / HTTP/1.1\r\nхлам"),
        Err(HeadError::BadHeader(String::from("хлам")))
    );
}

#[test]
fn status_texts_are_from_the_lessons() {
    assert_eq!(status_text(200), "OK");
    assert_eq!(status_text(204), "No Content");
    assert_eq!(status_text(405), "Method Not Allowed");
    assert_eq!(status_text(413), "Content Too Large");
    assert_eq!(status_text(503), "Service Unavailable");
    assert_eq!(status_text(599), "Unknown");
}

#[test]
fn timeouts_become_timeout_on_any_platform() {
    for kind in [
        std::io::ErrorKind::WouldBlock,
        std::io::ErrorKind::TimedOut,
    ] {
        let error = std::io::Error::new(kind, String::from("молчание"));
        assert_eq!(classify(&error), Outcome::Timeout, "{kind:?}");
    }
}

#[test]
fn a_gone_client_is_not_our_fault() {
    for kind in [
        std::io::ErrorKind::ConnectionReset,
        std::io::ErrorKind::ConnectionAborted,
        std::io::ErrorKind::UnexpectedEof,
        std::io::ErrorKind::NotConnected,
        std::io::ErrorKind::BrokenPipe,
    ] {
        let error = std::io::Error::new(kind, String::from("уход"));
        assert_eq!(classify(&error), Outcome::Gone, "{kind:?}");
    }
}

#[test]
fn everything_else_is_ours() {
    let error = std::io::Error::new(std::io::ErrorKind::Other, String::from("сбой"));
    assert_eq!(classify(&error), Outcome::Ours);
}
