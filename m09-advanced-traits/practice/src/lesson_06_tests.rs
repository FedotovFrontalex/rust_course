//! Тесты к задачам урока 9.6.

use super::*;

#[test]
fn door_moves_between_states() {
    let door = Door::closed("склад").open();
    assert_eq!(door.name(), "склад");
    let again = door.close().open();
    assert_eq!(again.name(), "склад");
}

#[test]
fn review_rejects_empty_and_publishes_checked() {
    let rejected = Document::draft("").review().err().unwrap();
    assert_eq!(rejected, "пустой документ");
    let published = Document::draft("инструкция").review().unwrap().publish();
    assert_eq!(published.text(), "инструкция");
}

#[test]
fn query_builder_chains() {
    assert_eq!(Query::builder("users").build().sql(), "SELECT * FROM users");
    let query = Query::builder("users").filter("age > 18").limit(5).build();
    assert_eq!(query.sql(), "SELECT * FROM users WHERE age > 18 LIMIT 5");
}

#[test]
fn mail_requires_recipient() {
    let summary = Mail::draft().subject("Отчёт").to("anna@example.org").summary();
    assert_eq!(summary, "кому: anna@example.org, тема: Отчёт");
    let other = Mail::draft().to("boris@example.org").subject("План").summary();
    assert_eq!(other, "кому: boris@example.org, тема: План");
}

#[test]
fn starred_order_collects_items() {
    let receipt = Order::empty().add("кот", 100).add("пёс", 50).receipt();
    assert_eq!(receipt, "товары: кот, пёс; сумма: 150");
}
