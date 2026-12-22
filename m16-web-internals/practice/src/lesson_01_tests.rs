//! Тесты к задачам урока 16.1.

use super::*;

#[test]
fn request_line_splits_into_three_parts() {
    assert_eq!(
        parse_request_line("GET /help HTTP/1.1"),
        Ok(("GET", "/help", "HTTP/1.1"))
    );
    assert_eq!(
        parse_request_line("POST /a?q=1 HTTP/1.1"),
        Ok(("POST", "/a?q=1", "HTTP/1.1"))
    );
}

#[test]
fn request_line_explains_what_is_wrong() {
    assert_eq!(parse_request_line("GET /"), Err(LineError::TooFewParts));
    assert_eq!(
        parse_request_line("GET /a HTTP/1.1 extra"),
        Err(LineError::TooManyParts)
    );
    assert_eq!(
        parse_request_line("GET /a HTTP/2"),
        Err(LineError::BadVersion(String::from("HTTP/2")))
    );
    assert_eq!(
        parse_request_line("GET /a http"),
        Err(LineError::BadVersion(String::from("http")))
    );
}

#[test]
fn header_lookup_is_case_insensitive() {
    let head = "POST /o HTTP/1.1\r\nContent-Type: text/html\r\nContent-Length: 5";
    assert_eq!(
        header_value(head, "content-TYPE").as_deref(),
        Some("text/html")
    );
    assert_eq!(header_value(head, "X-Missing"), None);
}

#[test]
fn header_lookup_trims_and_takes_the_first() {
    let head = "GET / HTTP/1.1\r\nHost:example.org\r\nX-A: one\r\nX-A: two";
    assert_eq!(header_value(head, "host").as_deref(), Some("example.org"));
    assert_eq!(header_value(head, "x-a").as_deref(), Some("one"));
}

#[test]
fn content_length_reads_the_header() {
    let head = "POST / HTTP/1.1\r\nContent-Length: 25\r\n";
    assert_eq!(content_length(head), Ok(Some(25)));
    assert_eq!(content_length("GET / HTTP/1.1"), Ok(None));
    let same = "POST / HTTP/1.1\r\nContent-Length: 25\r\nContent-Length: 25";
    assert_eq!(content_length(same), Ok(Some(25)));
}

#[test]
fn content_length_explains_conflicts() {
    let conflict = "POST / HTTP/1.1\r\nContent-Length: 25\r\nContent-Length: 30";
    assert_eq!(content_length(conflict), Err(LengthError::Conflict));
    let garbage = "POST / HTTP/1.1\r\nContent-Length: много";
    assert_eq!(
        content_length(garbage),
        Err(LengthError::NotNumber(String::from("много")))
    );
}

#[test]
fn some_answers_have_no_body() {
    for status in [100, 150, 199, 204, 304] {
        assert!(cannot_have_body(status), "{status}");
    }
    for status in [200, 201, 404, 500] {
        assert!(!cannot_have_body(status), "{status}");
    }
}

#[test]
fn chunks_are_joined_in_order() {
    let message = "4\r\nWiki\r\n6\r\npedia!\r\n0\r\n\r\n";
    assert_eq!(decode_chunked(message), Ok(String::from("Wikipedia!")));
    let letters = "A\r\n0123456789\r\n0\r\n\r\n";
    assert_eq!(decode_chunked(letters), Ok(String::from("0123456789")));
}

#[test]
fn chunk_sizes_count_bytes() {
    let message = "d\r\n пример\r\n0\r\n\r\n";
    assert_eq!(decode_chunked(message), Ok(String::from(" пример")));
}

#[test]
fn broken_chunks_are_errors() {
    assert_eq!(decode_chunked("4\r\nWik"), Err(ChunkError::Truncated));
    assert_eq!(
        decode_chunked("xyz\r\nWiki\r\n0\r\n\r\n"),
        Err(ChunkError::BadSize(String::from("xyz")))
    );
    assert_eq!(decode_chunked("4\r\nWiki"), Err(ChunkError::NoSeparator));
    assert_eq!(decode_chunked("4"), Err(ChunkError::NoSize));
}

#[test]
fn frame_reads_requests_without_bodies() {
    let second = "GET /b HTTP/1.1\r\nHost: x\r\n\r\n";
    let buffer = format!("GET /a HTTP/1.1\r\nHost: x\r\n\r\n{second}");
    let (message, rest) = next_message(&buffer).expect("полное сообщение");
    assert_eq!(message, "GET /a HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(rest, second);
}

#[test]
fn frame_reads_a_request_with_a_body() {
    let body = "{\"item\": \"mug\", \"qty\": 2}";
    let buffer = format!("POST /orders HTTP/1.1\r\nHost: x\r\nContent-Length: 25\r\n\r\n{body}");
    let (message, rest) = next_message(&buffer).expect("полное сообщение");
    assert_eq!(message, buffer);
    assert_eq!(rest, "");
}

#[test]
fn frame_explains_a_truncated_stream() {
    let buffer = "POST /o HTTP/1.1\r\nContent-Length: 25\r\n\r\nshort";
    assert_eq!(next_message(buffer), Err(FrameError::Short));
    assert_eq!(next_message("GET /a HTTP/1.1"), Err(FrameError::Incomplete));
    let bad = "POST /o HTTP/1.1\r\nContent-Length: abc\r\n\r\n";
    assert_eq!(next_message(bad), Err(FrameError::BadLength));
}
