//! Юнит-тесты задач урока 14.6: чистые функции на типах `syn`.
//!
//! Запуск из папки `derive`: `cargo test`.
//! Проверка эталонных решений: `cargo test --features solutions`.
//!
//! Эти функции работают с типами `proc_macro2`, а не `proc_macro`, поэтому
//! их можно вызывать в обычных тестах: вход собирается из строки текста
//! `syn::parse_str`, а результат сравнивается с шаблоном `quote!`.

use crate::expand::{check_struct, default_field_names, type_name_method};
use quote::quote;
use syn::DeriveInput;

#[test]
fn type_name_method_generates_the_method() {
    let input: DeriveInput = syn::parse_str("struct Report;").unwrap();
    let output = type_name_method(&input);
    let expected = quote! {
        impl Report {
            pub fn type_name() -> &'static str {
                "Report"
            }
        }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn type_name_method_works_for_enums() {
    let input: DeriveInput = syn::parse_str("enum Color { Red }").unwrap();
    let output = type_name_method(&input);
    let expected = quote! {
        impl Color {
            pub fn type_name() -> &'static str {
                "Color"
            }
        }
    };

    assert_eq!(output.to_string(), expected.to_string());
}

#[test]
fn default_field_names_lists_marked_fields() {
    let input: DeriveInput = syn::parse_str(
        "struct Config { host: String, #[builder(default)] port: u16 }",
    )
    .unwrap();

    assert_eq!(default_field_names(&input).unwrap(), ["port"]);
}

#[test]
fn default_field_names_is_empty_without_the_attribute() {
    let input: DeriveInput = syn::parse_str("struct Config { host: String }").unwrap();

    assert!(default_field_names(&input).unwrap().is_empty());
}

#[test]
fn default_field_names_rejects_an_unknown_option() {
    let input: DeriveInput =
        syn::parse_str("struct Config { #[builder(qqq)] host: u8 }").unwrap();

    assert!(default_field_names(&input).is_err());
}

#[test]
fn check_struct_accepts_a_struct() {
    let input: DeriveInput = syn::parse_str("struct Point { x: i32 }").unwrap();

    assert!(check_struct(&input).is_ok());
}

#[test]
fn check_struct_rejects_an_enum() {
    let input: DeriveInput = syn::parse_str("enum Color { Red }").unwrap();
    let error = check_struct(&input).unwrap_err();

    assert_eq!(error.to_string(), "ожидалась структура");
}

#[test]
fn check_struct_rejects_a_tuple_struct() {
    let input: DeriveInput = syn::parse_str("struct Pair(i32, i32);").unwrap();
    let error = check_struct(&input).unwrap_err();

    assert_eq!(
        error.to_string(),
        "ожидалась структура с именованными полями"
    );
}
