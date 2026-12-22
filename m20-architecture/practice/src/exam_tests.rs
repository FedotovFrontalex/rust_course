//! Тесты к практическим задачам экзамена Модуля 20.

use super::*;

#[test]
fn user_id_rejects_zero() {
    assert_eq!(user_id(7), Ok(UserId(7)));
    assert_eq!(user_id(0), Err("идентификатор не может быть нулём"));
}

#[test]
fn user_id_value_reads_field() {
    let user = user_id(42).expect("идентификатор");
    assert_eq!(user_id_value(&user), 42);
}

#[test]
fn build_url_joins_parts() {
    assert_eq!(build_url("api.ru", Some(9000), "/v1"), "api.ru:9000/v1");
    assert_eq!(build_url("api.ru", None, "/v1"), "api.ru/v1");
    assert_eq!(build_url("api.ru", None, "/"), "api.ru/");
}

#[test]
fn advance_walks_the_machine() {
    assert_eq!(advance(&OrderState::Draft), OrderState::Paid);
    assert_eq!(advance(&OrderState::Paid), OrderState::Shipped);
    assert_eq!(advance(&OrderState::Shipped), OrderState::Shipped);
}

#[test]
fn http_status_maps_errors() {
    assert_eq!(http_status(&AppError::NotFound { id: 9 }), 404);
    assert_eq!(http_status(&AppError::BadRequest), 400);
    assert_eq!(http_status(&AppError::Internal), 500);
}
