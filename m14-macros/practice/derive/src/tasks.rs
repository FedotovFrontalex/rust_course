//! Ваши решения задач с процедурными макросами (уроки 14.3–14.6).
//!
//! Точки входа с атрибутами `#[proc_macro_derive]`, `#[proc_macro_attribute]`
//! и `#[proc_macro]` объявлены в `lib.rs` и передают работу функциям этого
//! модуля. Урок за уроком вы наполняете его решениями.
//!
//! Заглушки возвращают заведомо неверный, но компилируемый код: тесты
//! собираются и падают, пока задача не решена.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{DeriveInput, Ident, ItemFn, LitInt, ReturnType, Token};

/// Задача 1 урока 14.3. Создаёт функцию `answer`, возвращающую 42.
pub fn answer(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "fn answer() -> u32 { 0 }".parse().unwrap()
}

/// Задача 2 урока 14.3. Повторяет строку: `repeat!("аб", 3)` даёт `"абабаб"`.
pub fn repeat(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "::std::string::String::new()".parse().unwrap()
}

/// Задача 3 урока 14.3. Возвращает текст аргументов строковым литералом.
///
/// `describe!(1 + 2)` даёт строку `"1 + 2"`.
pub fn describe(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "\"\"".parse().unwrap()
}

/// Задача 4 урока 14.3. Возвращает число полей структуры.
pub fn field_count(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "0usize".parse().unwrap()
}

/// Задача 5 урока 14.3 со звёздочкой. Возвращает сумму аргументов и их количество.
pub fn sum_and_count(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "(0, 0usize)".parse().unwrap()
}

/// Задача 1 урока 14.4. Выводит имя типа: `Report::type_name()`.
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    let name = &syn::parse_macro_input!(input as DeriveInput).ident;

    // TODO: замените заглушку
    quote! {
        impl #name {
            pub fn type_name() -> &'static str {
                "не решено"
            }
        }
    }
    .into()
}

/// Задача 2 урока 14.4. Выводит список имён полей структуры.
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let name = &syn::parse_macro_input!(input as DeriveInput).ident;

    // TODO: замените заглушку
    quote! {
        impl #name {
            pub fn field_names() -> ::std::vec::Vec<&'static str> {
                ::std::vec::Vec::new()
            }
        }
    }
    .into()
}

/// Задача 3 урока 14.4. Выводит список имён вариантов перечисления.
pub fn derive_variant_names(input: TokenStream) -> TokenStream {
    let name = &syn::parse_macro_input!(input as DeriveInput).ident;

    // TODO: замените заглушку
    quote! {
        impl #name {
            pub fn variant_names() -> ::std::vec::Vec<&'static str> {
                ::std::vec::Vec::new()
            }
        }
    }
    .into()
}

/// Задача 4 урока 14.4. Выводит метод `describe`.
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let name = &syn::parse_macro_input!(input as DeriveInput).ident;

    // TODO: замените заглушку
    quote! {
        impl #name {
            pub fn describe(&self) -> ::std::string::String {
                ::std::string::String::new()
            }
        }
    }
    .into()
}

/// Задача 5 урока 14.4 со звёздочкой. Выводит строителя с методом `builder()`.
pub fn derive_builder(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: решите задачу — пока функция возвращает пустой поток,
    // тесты задачи 5 не компилируются
    TokenStream::new()
}

/// Задача 1 урока 14.5. Повторяет элемент: `matrix![0; 2; 3]` даёт `vec![vec![0; 3]; 2]`.
pub fn matrix(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "::std::vec::Vec::<::std::vec::Vec<i32>>::new()".parse().unwrap()
}

/// Задача 2 урока 14.5. Добавляет функции псевдоним: `#[alias(add)]`.
pub fn alias(attr: TokenStream, item: TokenStream) -> TokenStream {
    let alias = syn::parse_macro_input!(attr as Ident);
    let item = syn::parse_macro_input!(item as ItemFn);
    let inputs = &item.sig.inputs;
    let output = &item.sig.output;

    // TODO: замените заглушку: псевдоним должен передавать аргументы исходной функции
    quote! {
        #item

        fn #alias(#inputs) #output {
            ::core::unreachable!("решите задачу 2")
        }
    }
    .into()
}

/// Элемент `constants!`: имя и значение через `=`.
struct NameValue {
    name: Ident,
    value: LitInt,
}

impl syn::parse::Parse for NameValue {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![=]>()?;
        let value: LitInt = input.parse()?;
        Ok(Self { name, value })
    }
}

/// Задача 3 урока 14.5. Создаёт константы: `constants!(MAX = 300, MIN = 10);`.
pub fn constants(input: TokenStream) -> TokenStream {
    let parser = Punctuated::<NameValue, Comma>::parse_terminated;
    let definitions = syn::parse_macro_input!(input with parser);
    let names = definitions.iter().map(|definition| &definition.name);

    // TODO: замените заглушку: подставьте значения из аргументов
    quote! {
        #(
            pub const #names: i32 = 0;
        )*
    }
    .into()
}

/// Задача 4 урока 14.5. Вызывает функцию несколько раз: `#[times(3)]`.
pub fn times(attr: TokenStream, item: TokenStream) -> TokenStream {
    let times = syn::parse_macro_input!(attr as LitInt).base10_parse::<usize>();
    let item = syn::parse_macro_input!(item as ItemFn);
    let name = &item.sig.ident;
    let returns = match &item.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    };
    let mut inner = item.clone();
    inner.sig.ident = format_ident!("__{}", name);
    let _ = times;

    // TODO: замените заглушку: вызовите исходную функцию нужное число раз
    quote! {
        #inner

        fn #name() -> ::std::vec::Vec<#returns> {
            ::std::vec::Vec::new()
        }
    }
    .into()
}

/// Задача 5 урока 14.5 со звёздочкой. Язык маршрутов: `routes! { home: "/" }`.
pub fn routes(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: решите задачу — пока функция возвращает пустой поток,
    // тесты задачи 5 не компилируются
    TokenStream::new()
}

/// Задача 1 урока 14.6. Возвращает код метода `type_name` для типа.
///
/// Работает с типами `proc_macro2`, поэтому проверяется юнит-тестами
/// в файле `tests.rs`.
pub fn type_name_method(input: &DeriveInput) -> TokenStream2 {
    let _ = input;
    // TODO: замените заглушку
    quote! {}
}

/// Задача 2 урока 14.6. Возвращает имена полей с атрибутом `#[builder(default)]`.
///
/// Неизвестный параметр атрибута — ошибка `syn::Error`.
pub fn default_field_names(input: &DeriveInput) -> syn::Result<Vec<String>> {
    let _ = input;
    // TODO: замените заглушку
    Ok(Vec::new())
}

/// Задача 3 урока 14.6. Проверяет, что вход — структура с именованными полями.
///
/// Для другого входа возвращает ошибку `syn::Error` с понятным текстом.
pub fn check_struct(input: &DeriveInput) -> syn::Result<()> {
    let _ = input;
    // TODO: замените заглушку
    Ok(())
}

/// Задача 2 экзамена. Выводит метод `is_default`:
/// верен, когда каждое поле структуры равно значению по умолчанию.
///
/// Поле с атрибутом `#[is_default(skip)]` не сравнивается.
pub fn derive_is_default(input: TokenStream) -> TokenStream {
    // TODO: замените заглушку: метод всегда возвращает `false`
    let input = syn::parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    quote! {
        impl #name {
            pub fn is_default(&self) -> bool {
                false
            }
        }
    }
    .into()
}

/// Задача 3 экзамена. Выбирает форму слова по числу:
/// `plural!(2, "файл", "файла", "файлов")` даёт `"файла"`.
pub fn plural(input: TokenStream) -> TokenStream {
    let _ = input;
    // TODO: замените заглушку
    "\"\"".parse().unwrap()
}
