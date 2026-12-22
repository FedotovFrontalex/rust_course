//! Интеграционные тесты макроса `derive(Validate)`.

use validate::{Order, Validate};

fn order(quantity: u32, customer: &str) -> Order {
    Order::new(quantity, customer)
}

#[test]
fn valid_order_passes() {
    assert_eq!(order(2, "Анна").validate(), Ok(()));
}

#[test]
fn upper_bounds_are_included() {
    assert_eq!(order(1000, "Анна").validate(), Ok(()));
}

#[test]
fn zero_quantity_is_rejected() {
    assert_eq!(
        order(0, "Анна").validate(),
        Err(String::from("поле `quantity`: число вне диапазона (min = 1, max = 1000)"))
    );
}

#[test]
fn too_large_quantity_is_rejected() {
    assert_eq!(
        order(1001, "Анна").validate(),
        Err(String::from("поле `quantity`: число вне диапазона (min = 1, max = 1000)"))
    );
}

#[test]
fn empty_customer_is_rejected() {
    assert_eq!(
        order(2, "").validate(),
        Err(String::from("поле `customer`: длина вне диапазона (min = 1, max = 64)"))
    );
}

#[test]
fn long_customer_is_rejected() {
    let customer = "я".repeat(65);

    assert_eq!(
        order(2, &customer).validate(),
        Err(String::from("поле `customer`: длина вне диапазона (min = 1, max = 64)"))
    );
}

#[test]
fn length_counts_characters_not_bytes() {
    let customer = "я".repeat(64);

    assert_eq!(order(2, &customer).validate(), Ok(()));
}

#[test]
fn first_broken_field_is_reported() {
    assert_eq!(
        order(0, "").validate(),
        Err(String::from("поле `quantity`: число вне диапазона (min = 1, max = 1000)"))
    );
}

#[derive(Validate)]
struct Profile {
    #[validate(length(max = 5))]
    name: String,
    #[validate(range(min = 18))]
    age: u8,
    #[validate(range(min = 0, max = 1))]
    ratio: f64,
}

fn profile(name: &str, age: u8, ratio: f64) -> Profile {
    Profile {
        name: String::from(name),
        age,
        ratio,
    }
}

#[test]
fn option_max_alone_is_enough() {
    let short = profile("Анна", 20, 0.5);
    let long = profile("Александр", 20, 0.5);

    assert_eq!(short.validate(), Ok(()));
    assert_eq!(
        long.validate(),
        Err(String::from("поле `name`: длина вне диапазона (max = 5)"))
    );
}

#[test]
fn option_min_alone_is_enough() {
    let young = profile("Анна", 17, 0.5);

    assert_eq!(
        young.validate(),
        Err(String::from("поле `age`: число вне диапазона (min = 18)"))
    );
}

#[test]
fn range_works_for_fractions() {
    let broken = profile("Анна", 20, 1.5);

    assert_eq!(
        broken.validate(),
        Err(String::from("поле `ratio`: число вне диапазона (min = 0, max = 1)"))
    );
}
