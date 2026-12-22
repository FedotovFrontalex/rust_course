//! Тесты к задачам урока 20.2. «Классические паттерны».

use super::*;

#[test]
fn request_query_builds_url() {
    let params = [("k", "1"), ("m", "2")];
    assert_eq!(request_query("api.ru", &params), "api.ru?k=1&m=2");
    assert_eq!(request_query("api.ru", &[]), "api.ru");
}

#[test]
fn collect_filtered_uses_strategy() {
    let items = [1, 2, 3, 4];
    assert_eq!(collect_filtered(&items, &EvenFilter), vec![2, 4]);
    assert!(collect_filtered(&[], &EvenFilter).is_empty());
}

#[test]
fn advance_walks_the_machine() {
    assert_eq!(advance(&OrderState::Draft), OrderState::Paid);
    assert_eq!(advance(&OrderState::Paid), OrderState::Shipped);
    assert_eq!(advance(&OrderState::Shipped), OrderState::Shipped);
}

#[test]
fn sum_over_channel_collects_from_thread() {
    assert_eq!(sum_over_channel(&[1, 2, 3]), 6);
    assert_eq!(sum_over_channel(&[]), 0);
    assert_eq!(sum_over_channel(&[-1, 1]), 0);
}

#[test]
fn count_numbers_walks_the_tree() {
    assert_eq!(count_numbers(&Json::Num(1)), 1);
    assert_eq!(count_numbers(&Json::Str(String::from("текст"))), 0);
    let tree = Json::Arr(vec![
        Json::Num(1),
        Json::Str(String::from("а")),
        Json::Arr(vec![Json::Num(2), Json::Num(3)]),
    ]);
    assert_eq!(count_numbers(&tree), 3);
}
