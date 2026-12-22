//! Процедурный макрос `derive(Validate)` — проект Модуля 14.
//!
//! Порождает метод `validate(&self) -> Result<(), String>`, который проверяет
//! поля структуры по правилам из вспомогательного атрибута `#[validate(...)]`:
//! `range(min = …, max = …)` — для чисел, `length(min = …, max = …)` — для строк.
//!
//! ```ignore
//! #[derive(Validate)]
//! struct Order {
//!     #[validate(range(min = 1, max = 1000))]
//!     quantity: u32,
//!     #[validate(length(min = 1, max = 64))]
//!     customer: String,
//!     note: String,
//! }
//! ```
//!
//! Пример помечен `ignore`: макрос нельзя вызвать в крейте, где он определён.
//!
//! Точка входа тонкая: разбор, вызов `expand` и превращение ошибки в сообщение
//! компилятора. Вся логика — в чистой функции `expand`, поэтому проверяется
//! юнит-тестами в этом же файле.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Data, DeriveInput, Field, Fields, Ident, LitInt, Token};

/// Выводит для структуры метод `validate(&self) -> Result<(), String>`.
///
/// Правила задаются вспомогательным атрибутом `#[validate(...)]` над полем:
/// `range(min = 1, max = 1000)` для числа или `length(min = 1)` для строки.
#[proc_macro_derive(Validate, attributes(validate))]
pub fn derive_validate(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    expand(&input)
        .map(Into::into)
        .unwrap_or_else(|error| error.to_compile_error().into())
}

/// Порождает код метода `validate` или ошибку с указателем на вход.
fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let fields = named_fields(input)?;

    let mut checks = Vec::new();
    for field in fields {
        let field_name = field.ident.clone().expect("у поля есть имя");
        for rule in rules_of(field)? {
            checks.push(rule.check(&field_name)?);
        }
    }

    Ok(quote! {
        impl #name {
            pub fn validate(&self) -> ::core::result::Result<(), ::std::string::String> {
                #(#checks)*
                ::core::result::Result::Ok(())
            }
        }
    })
}

/// Именованные поля структуры; для остального — ошибка с указателем на вход.
fn named_fields(input: &DeriveInput) -> syn::Result<&Punctuated<Field, Comma>> {
    let fields = match &input.data {
        Data::Struct(data) => &data.fields,
        _ => return Err(syn::Error::new_spanned(input, "ожидалась структура")),
    };
    match fields {
        Fields::Named(fields) => Ok(&fields.named),
        _ => Err(syn::Error::new_spanned(input, "ожидалась структура с именованными полями")),
    }
}

/// Правила `#[validate(...)]` одного поля — в порядке объявления.
fn rules_of(field: &Field) -> syn::Result<Vec<Rule>> {
    let mut rules = Vec::new();
    for attr in &field.attrs {
        if attr.path().is_ident("validate") {
            let list = attr.parse_args_with(Punctuated::<Rule, Comma>::parse_terminated)?;
            rules.extend(list);
        }
    }
    Ok(rules)
}

/// Одно правило: имя (`range` или `length`) и параметры `имя = число`.
struct Rule {
    kind: Ident,
    options: Punctuated<(Ident, Token![=], LitInt), Comma>,
}

impl Parse for Rule {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let kind: Ident = input.parse()?;
        let content;
        syn::parenthesized!(content in input);

        Ok(Self {
            kind,
            options: content.call(Punctuated::parse_terminated)?,
        })
    }
}

impl Rule {
    /// Код одной проверки поля `field_name`.
    fn check(&self, field_name: &Ident) -> syn::Result<TokenStream2> {
        let field = field_name.to_string();
        let (read, label) = match self.kind.to_string().as_str() {
            "range" => (quote! { self.#field_name }, "число"),
            "length" => (quote! { self.#field_name.chars().count() }, "длина"),
            other => {
                let message =
                    format!("неизвестное правило `{other}`: ожидается `range` или `length`");
                return Err(syn::Error::new_spanned(&self.kind, message));
            }
        };

        let mut bounds = Vec::new();
        let mut limits = Vec::new();
        for (option, _, value) in &self.options {
            let bound = match option.to_string().as_str() {
                "min" => quote! { #value <= value },
                "max" => quote! { value <= #value },
                other => {
                    let message =
                        format!("неизвестный параметр `{other}`: ожидается `min` или `max`");
                    return Err(syn::Error::new_spanned(option, message));
                }
            };
            bounds.push(bound);
            limits.push(format!("{option} = {value}"));
        }
        let joined = bounds
            .into_iter()
            .reduce(|left, right| quote! { #left && #right });
        let condition = match joined {
            Some(condition) => condition,
            None => {
                let message = "у правила должен быть параметр `min` или `max`";
                return Err(syn::Error::new_spanned(&self.kind, message));
            }
        };
        let limits = limits.join(", ");
        let message = format!("поле `{field}`: {label} вне диапазона ({limits})");

        Ok(quote! {
            {
                let value = #read;
                if !(#condition) {
                    return ::core::result::Result::Err(::std::string::String::from(#message));
                }
            }
        })
    }
}

/// Юнит-тесты логики: вход собирается из текста, результат сравнивается с шаблоном.
#[cfg(test)]
mod tests {
    use super::*;

    fn expand_of(source: &str) -> syn::Result<TokenStream2> {
        expand(&syn::parse_str::<DeriveInput>(source)?)
    }

    fn rendered(source: &str) -> String {
        expand_of(source).unwrap().to_string()
    }

    #[test]
    fn field_without_rules_adds_no_checks() {
        let expected = quote! {
            impl Point {
                pub fn validate(&self) -> ::core::result::Result<(), ::std::string::String> {
                    ::core::result::Result::Ok(())
                }
            }
        };

        assert_eq!(rendered("struct Point { x: i32 }"), expected.to_string());
    }

    #[test]
    fn range_rule_becomes_a_check() {
        let expected = quote! {
            impl Sample {
                pub fn validate(&self) -> ::core::result::Result<(), ::std::string::String> {
                    {
                        let value = self.value;
                        if !(1 <= value && value <= 9) {
                            return ::core::result::Result::Err(::std::string::String::from(
                                "поле `value`: число вне диапазона (min = 1, max = 9)",
                            ));
                        }
                    }
                    ::core::result::Result::Ok(())
                }
            }
        };

        let output = rendered("struct Sample { #[validate(range(min = 1, max = 9))] value: u8 }");

        assert_eq!(output, expected.to_string());
    }

    #[test]
    fn length_rule_counts_characters() {
        let expected = quote! {
            impl User {
                pub fn validate(&self) -> ::core::result::Result<(), ::std::string::String> {
                    {
                        let value = self.name.chars().count();
                        if !(value <= 5) {
                            return ::core::result::Result::Err(::std::string::String::from(
                                "поле `name`: длина вне диапазона (max = 5)",
                            ));
                        }
                    }
                    ::core::result::Result::Ok(())
                }
            }
        };

        let output = rendered("struct User { #[validate(length(max = 5))] name: String }");

        assert_eq!(output, expected.to_string());
    }

    #[test]
    fn checks_keep_the_order_of_the_fields() {
        let expected = quote! {
            impl Sample {
                pub fn validate(&self) -> ::core::result::Result<(), ::std::string::String> {
                    {
                        let value = self.count;
                        if !(0 <= value) {
                            return ::core::result::Result::Err(::std::string::String::from(
                                "поле `count`: число вне диапазона (min = 0)",
                            ));
                        }
                    }
                    {
                        let value = self.name.chars().count();
                        if !(1 <= value) {
                            return ::core::result::Result::Err(::std::string::String::from(
                                "поле `name`: длина вне диапазона (min = 1)",
                            ));
                        }
                    }
                    ::core::result::Result::Ok(())
                }
            }
        };
        let source = "struct Sample { #[validate(range(min = 0))] count: u8, \
                      #[validate(length(min = 1))] name: String }";

        assert_eq!(rendered(source), expected.to_string());
    }

    #[test]
    fn enum_is_rejected() {
        let error = expand_of("enum Color { Red }").unwrap_err();

        assert_eq!(error.to_string(), "ожидалась структура");
    }

    #[test]
    fn tuple_struct_is_rejected() {
        let error = expand_of("struct Pair(i32, i32);").unwrap_err();

        assert_eq!(
            error.to_string(),
            "ожидалась структура с именованными полями"
        );
    }

    #[test]
    fn unknown_rule_is_named() {
        let error = expand_of("struct S { #[validate(weight(max = 1))] value: u8 }").unwrap_err();

        assert_eq!(
            error.to_string(),
            "неизвестное правило `weight`: ожидается `range` или `length`"
        );
    }

    #[test]
    fn unknown_option_is_named() {
        let error = expand_of("struct S { #[validate(range(least = 1))] value: u8 }").unwrap_err();

        assert_eq!(
            error.to_string(),
            "неизвестный параметр `least`: ожидается `min` или `max`"
        );
    }

    #[test]
    fn rule_without_options_is_rejected() {
        let error = expand_of("struct S { #[validate(range())] value: u8 }").unwrap_err();

        assert_eq!(
            error.to_string(),
            "у правила должен быть параметр `min` или `max`"
        );
    }
}
