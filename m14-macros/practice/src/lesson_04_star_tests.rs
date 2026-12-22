//! Тесты к задаче 5 урока 14.4: derive-макрос `Builder`.

use m14_derive::Builder;

#[derive(Debug, Builder)]
struct Server {
    host: String,
    port: u16,
    #[builder(default)]
    verbose: bool,
}

#[test]
fn builder_sets_every_field() {
    let server = Server::builder()
        .host(String::from("localhost"))
        .port(8080)
        .build()
        .expect("обязательные поля заданы");

    assert_eq!(server.host, "localhost");
    assert_eq!(server.port, 8080);
    assert!(!server.verbose);
}

#[test]
fn builder_reports_a_missing_field() {
    let error = Server::builder().build().expect_err("поле host не задано");

    assert_eq!(error, "поле `host` не задано");
}

#[test]
fn builder_accepts_a_defaulted_field_explicitly() {
    let server = Server::builder()
        .host(String::from("example.com"))
        .port(80)
        .verbose(true)
        .build()
        .expect("все поля заданы");

    assert!(server.verbose);
}
