//! Эталонные решения задач с процедурными макросами (уроки 14.3–14.6).
//!
//! Собираются только с функцией `solutions` крейта `m14_derive`; точки входа
//! в `lib.rs` при этом передают работу функциям этого модуля, а не модулю
//! `tasks`.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{
    Data, DeriveInput, Expr, Field, Fields, FnArg, Ident, ItemFn, ItemStruct, LitInt, LitStr,
    ReturnType, Token,
};

/// Аргументы `repeat!`: строка и число повторов.
struct TextTimes {
    text: LitStr,
    times: LitInt,
}

impl Parse for TextTimes {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let text: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let times: LitInt = input.parse()?;
        Ok(Self { text, times })
    }
}

/// Аргументы `matrix!`: значение и два числа через `;`.
struct MatrixArgs {
    value: LitInt,
    rows: LitInt,
    cols: LitInt,
}

impl Parse for MatrixArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let value: LitInt = input.parse()?;
        input.parse::<Token![;]>()?;
        let rows: LitInt = input.parse()?;
        input.parse::<Token![;]>()?;
        let cols: LitInt = input.parse()?;
        Ok(Self { value, rows, cols })
    }
}

/// Элемент `constants!`: имя и значение через `=`.
struct NameValue {
    name: Ident,
    value: LitInt,
}

impl Parse for NameValue {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![=]>()?;
        let value: LitInt = input.parse()?;
        Ok(Self { name, value })
    }
}

/// Элемент `routes!`: имя и путь через `:`.
struct RoutePath {
    name: Ident,
    path: LitStr,
}

impl Parse for RoutePath {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let path: LitStr = input.parse()?;
        Ok(Self { name, path })
    }
}

/// Задача 1 урока 14.3. Создаёт функцию `answer`, возвращающую 42.
pub fn answer(input: TokenStream) -> TokenStream {
    let _ = input;
    "fn answer() -> u32 { 42 }".parse().unwrap()
}

/// Задача 2 урока 14.3. Повторяет строку: `repeat!("аб", 3)` даёт `"абабаб"`.
pub fn repeat(input: TokenStream) -> TokenStream {
    match syn::parse2::<TextTimes>(input.into()) {
        Ok(TextTimes { text, times }) => {
            quote! { ::std::string::String::from(#text).repeat(#times) }.into()
        }
        Err(error) => error.to_compile_error().into(),
    }
}

/// Задача 3 урока 14.3. Возвращает текст аргументов строковым литералом.
///
/// `describe!(1 + 2)` даёт строку `"1 + 2"`.
pub fn describe(input: TokenStream) -> TokenStream {
    let text = LitStr::new(&input.to_string(), Span::call_site());

    quote! { #text }.into()
}

/// Задача 4 урока 14.3. Возвращает число полей структуры.
pub fn field_count(input: TokenStream) -> TokenStream {
    let item = syn::parse_macro_input!(input as ItemStruct);
    let count = item.fields.len();

    quote! { #count }.into()
}

/// Задача 5 урока 14.3 со звёздочкой. Возвращает сумму аргументов и их количество.
pub fn sum_and_count(input: TokenStream) -> TokenStream {
    let parser = Punctuated::<Expr, Comma>::parse_terminated;
    let values = match syn::parse::Parser::parse(parser, input.into()) {
        Ok(values) => values,
        Err(error) => return error.to_compile_error().into(),
    };
    let count = values.len();

    let mut sum: Expr = syn::parse_quote!(0);
    for value in &values {
        sum = syn::parse_quote!(#sum + #value);
    }

    quote! { (#sum, #count) }.into()
}

/// Задача 1 урока 14.4. Выводит имя типа: `Report::type_name()`.
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_type_name(&input))
}

/// Задача 2 урока 14.4. Выводит список имён полей структуры.
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_field_names(&input))
}

/// Задача 3 урока 14.4. Выводит список имён вариантов перечисления.
pub fn derive_variant_names(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_variant_names(&input))
}

/// Задача 4 урока 14.4. Выводит метод `describe`.
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_describe(&input))
}

/// Задача 5 урока 14.4 со звёздочкой. Выводит строителя с методом `builder()`.
pub fn derive_builder(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_builder(&input))
}

/// Превращает результат раскрытия в поток токенов, а ошибку — в сообщение компилятора.
fn finish(result: syn::Result<TokenStream2>) -> TokenStream {
    result
        .map(Into::into)
        .unwrap_or_else(|error| error.to_compile_error().into())
}

fn expand_type_name(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let text = LitStr::new(&name.to_string(), Span::call_site());

    Ok(quote! {
        impl #name {
            pub fn type_name() -> &'static str {
                #text
            }
        }
    })
}

fn expand_field_names(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let fields = named_fields(input)?;
    let names = fields
        .iter()
        .filter_map(|field| field.ident.as_ref())
        .map(|ident| ident.to_string())
        .collect::<Vec<_>>();

    Ok(quote! {
        impl #name {
            pub fn field_names() -> ::std::vec::Vec<&'static str> {
                ::std::vec![#(#names),*]
            }
        }
    })
}

fn expand_variant_names(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let variants = match &input.data {
        Data::Enum(data) => &data.variants,
        _ => {
            return Err(syn::Error::new_spanned(
                input,
                "VariantNames выводится только для перечислений",
            ));
        }
    };
    let names = variants
        .iter()
        .map(|variant| variant.ident.to_string())
        .collect::<Vec<_>>();

    Ok(quote! {
        impl #name {
            pub fn variant_names() -> ::std::vec::Vec<&'static str> {
                ::std::vec![#(#names),*]
            }
        }
    })
}

fn expand_describe(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let fields = named_fields(input)?;
    let names = fields
        .iter()
        .filter_map(|field| field.ident.clone())
        .collect::<Vec<Ident>>();
    let pattern = names
        .iter()
        .map(|name| format!("{name}: {{:?}}"))
        .collect::<Vec<_>>()
        .join(", ");
    let pattern = LitStr::new(&pattern, Span::call_site());

    Ok(quote! {
        impl #name {
            pub fn describe(&self) -> ::std::string::String {
                ::std::format!(#pattern, #(self.#names),*)
            }
        }
    })
}

fn expand_builder(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let builder_name = format_ident!("{}Builder", name);
    let fields = named_fields(input)?;

    let mut names = Vec::new();
    let mut types = Vec::new();
    let mut values = Vec::new();
    for field in fields {
        let field_name = field.ident.clone().expect("у именованного поля есть имя");
        let value = if is_default(field)? {
            quote! { self.#field_name.unwrap_or_default() }
        } else {
            let message = format!("поле `{field_name}` не задано");
            quote! { self.#field_name.ok_or(#message)? }
        };
        names.push(field_name);
        types.push(&field.ty);
        values.push(value);
    }

    Ok(quote! {
        pub struct #builder_name {
            #(
                #names: ::std::option::Option<#types>,
            )*
        }

        impl #name {
            pub fn builder() -> #builder_name {
                #builder_name {
                    #(
                        #names: ::std::option::Option::None,
                    )*
                }
            }
        }

        impl #builder_name {
            #(
                pub fn #names(mut self, value: #types) -> Self {
                    self.#names = ::std::option::Option::Some(value);
                    self
                }
            )*

            pub fn build(self) -> ::core::result::Result<#name, ::std::string::String> {
                ::core::result::Result::Ok(#name {
                    #(
                        #names: #values,
                    )*
                })
            }
        }
    })
}

/// Именованные поля структуры; для остального — ошибка с указателем на вход.
fn named_fields(input: &DeriveInput) -> syn::Result<&Punctuated<Field, Comma>> {
    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Ok(&fields.named),
            _ => Err(syn::Error::new_spanned(
                input,
                "ожидалась структура с именованными полями",
            )),
        },
        _ => Err(syn::Error::new_spanned(input, "ожидалась структура")),
    }
}

/// Есть ли у поля атрибут `#[builder(default)]`.
fn is_default(field: &Field) -> syn::Result<bool> {
    let mut default = false;

    for attr in &field.attrs {
        if attr.path().is_ident("builder") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("default") {
                    default = true;
                    Ok(())
                } else {
                    Err(meta.error("ожидается `default`"))
                }
            })?;
        }
    }

    Ok(default)
}

/// Задача 1 урока 14.5. Повторяет элемент: `matrix![0; 2; 3]` даёт `vec![vec![0; 3]; 2]`.
pub fn matrix(input: TokenStream) -> TokenStream {
    match syn::parse2::<MatrixArgs>(input.into()) {
        Ok(MatrixArgs { value, rows, cols }) => {
            quote! { ::std::vec![::std::vec![#value; #cols]; #rows] }.into()
        }
        Err(error) => error.to_compile_error().into(),
    }
}

/// Задача 2 урока 14.5. Добавляет функции псевдоним: `#[alias(add)]`.
pub fn alias(attr: TokenStream, item: TokenStream) -> TokenStream {
    let alias = syn::parse_macro_input!(attr as Ident);
    let item = syn::parse_macro_input!(item as ItemFn);
    finish(expand_alias(alias, &item))
}

/// Задача 3 урока 14.5. Создаёт константы: `constants!(MAX = 300, MIN = 10);`.
pub fn constants(input: TokenStream) -> TokenStream {
    let parser = Punctuated::<NameValue, Comma>::parse_terminated;
    let definitions = match syn::parse::Parser::parse(parser, input.into()) {
        Ok(definitions) => definitions,
        Err(error) => return error.to_compile_error().into(),
    };
    let names = definitions.iter().map(|def| &def.name);
    let values = definitions.iter().map(|def| &def.value);

    quote! {
        #(
            pub const #names: i32 = #values;
        )*
    }
    .into()
}

/// Задача 4 урока 14.5. Вызывает функцию несколько раз: `#[times(3)]`.
pub fn times(attr: TokenStream, item: TokenStream) -> TokenStream {
    let times = syn::parse_macro_input!(attr as LitInt).base10_parse::<usize>();
    let item = syn::parse_macro_input!(item as ItemFn);
    finish(times.and_then(|times| expand_times(times, &item)))
}

/// Задача 5 урока 14.5 со звёздочкой. Язык маршрутов: `routes! { home: "/" }`.
pub fn routes(input: TokenStream) -> TokenStream {
    let routes = syn::parse_macro_input!(input as Routes);
    finish(expand_routes(&routes))
}

fn expand_alias(alias: Ident, item: &ItemFn) -> syn::Result<TokenStream2> {
    let name = &item.sig.ident;
    let output = &item.sig.output;

    // имена вида __arg0 подходят любым образцам параметров — даже `(a, b): (i32, i32)`:
    // псевдоним получает те же типы под новыми именами, и они же идут в вызов
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    for (index, argument) in item.sig.inputs.iter().enumerate() {
        match argument {
            FnArg::Typed(pattern) => {
                let value = format_ident!("__arg{}", index);
                let ty = &pattern.ty;
                parameters.push(quote! { #value: #ty });
                arguments.push(quote! { #value });
            }
            FnArg::Receiver(_) => {
                return Err(syn::Error::new_spanned(
                    argument,
                    "#[alias] работает только с функциями без self",
                ));
            }
        }
    }

    Ok(quote! {
        #item

        fn #alias(#(#parameters),*) #output {
            #name(#(#arguments),*)
        }
    })
}

fn expand_times(times: usize, item: &ItemFn) -> syn::Result<TokenStream2> {
    if !item.sig.inputs.is_empty() {
        return Err(syn::Error::new_spanned(
            &item.sig,
            "#[times] работает только с функциями без аргументов",
        ));
    }

    let name = &item.sig.ident;
    let inner_name = format_ident!("__{}", name);
    let mut inner = item.clone();
    inner.sig.ident = inner_name.clone();

    let returns = match &item.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    };
    let calls = (0..times)
        .map(|_| quote! { #inner_name() })
        .collect::<Vec<_>>();

    Ok(quote! {
        #inner

        fn #name() -> ::std::vec::Vec<#returns> {
            ::std::vec![#(#calls),*]
        }
    })
}

/// Содержимое `routes! { … }`: маршруты через запятую, каждый — `имя: "путь"`.
struct Routes(Punctuated<RoutePath, Comma>);

impl Parse for Routes {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        syn::braced!(content in input);
        Ok(Self(content.call(Punctuated::parse_terminated)?))
    }
}

fn expand_routes(routes: &Routes) -> syn::Result<TokenStream2> {
    let mut variants = Vec::new();
    let mut paths = Vec::new();
    for RoutePath { name, path } in routes.0.iter() {
        // `home` становится `Home`
        let mut variant = name.to_string();
        if let Some(first) = variant.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        variants.push(format_ident!("{}", variant));
        paths.push(path);
    }

    Ok(quote! {
        #[allow(dead_code)]
        pub enum Route {
            #(
                #variants,
            )*
        }

        impl Route {
            pub fn from_path(path: &str) -> ::std::option::Option<Route> {
                match path {
                    #(
                        #paths => ::std::option::Option::Some(Route::#variants),
                    )*
                    _ => ::std::option::Option::None,
                }
            }
        }
    })
}

/// Задача 1 урока 14.6. Возвращает код метода `type_name` для типа.
pub fn type_name_method(input: &DeriveInput) -> TokenStream2 {
    expand_type_name(input).expect("имя типа не может стать ошибкой")
}

/// Задача 2 урока 14.6. Возвращает имена полей с атрибутом `#[builder(default)]`.
pub fn default_field_names(input: &DeriveInput) -> syn::Result<Vec<String>> {
    let fields = named_fields(input)?;
    let mut names = Vec::new();

    for field in fields {
        if is_default(field)? {
            let name = field.ident.clone().expect("у именованного поля есть имя");
            names.push(name.to_string());
        }
    }

    Ok(names)
}

/// Задача 3 урока 14.6. Проверяет, что вход — структура с именованными полями.
pub fn check_struct(input: &DeriveInput) -> syn::Result<()> {
    named_fields(input).map(|_| ())
}

/// Задача 2 экзамена. Выводит метод `is_default`.
pub fn derive_is_default(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    finish(expand_is_default(&input))
}

/// Задача 3 экзамена. Выбирает форму слова по числу: `plural!(2, "файл", "файла", "файлов")`.
pub fn plural(input: TokenStream) -> TokenStream {
    let plural = syn::parse_macro_input!(input as Plural);

    expand_plural(plural).into()
}

/// Порождает `impl` с методом `is_default` или ошибку с указателем на вход.
fn expand_is_default(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    let data = match &input.data {
        Data::Struct(data) => data,
        _ => return Err(syn::Error::new_spanned(input, "ожидалась структура")),
    };

    let mut comparisons = Vec::new();
    for field in data.fields.iter() {
        let field_name = match &field.ident {
            Some(field_name) => field_name.clone(),
            None => {
                let message = "ожидалась структура с именованными полями";
                return Err(syn::Error::new_spanned(field, message));
            }
        };
        if is_skipped(field)? {
            continue;
        }
        let ty = &field.ty;
        comparisons.push(quote! {
            self.#field_name == <#ty as ::core::default::Default>::default()
        });
    }
    let condition = comparisons
        .into_iter()
        .reduce(|left, right| quote! { #left && #right })
        .unwrap_or(quote! { true });

    Ok(quote! {
        impl #name {
            pub fn is_default(&self) -> bool {
                #condition
            }
        }
    })
}

/// Верно, если поле помечено `#[is_default(skip)]`; другой аргумент — ошибка.
fn is_skipped(field: &Field) -> syn::Result<bool> {
    for attr in &field.attrs {
        if attr.path().is_ident("is_default") {
            let flags = attr.parse_args_with(Punctuated::<Ident, Comma>::parse_terminated)?;
            for flag in &flags {
                if flag != "skip" {
                    return Err(syn::Error::new_spanned(flag, "ожидается `skip`"));
                }
            }
            return Ok(true);
        }
    }
    Ok(false)
}

/// Аргументы макроса `plural!`: число и три формы слова.
struct Plural {
    count: Expr,
    one: LitStr,
    few: LitStr,
    many: LitStr,
}

impl Parse for Plural {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let count: Expr = input.parse()?;
        Comma::parse(input)?;
        let one: LitStr = input.parse()?;
        Comma::parse(input)?;
        let few: LitStr = input.parse()?;
        Comma::parse(input)?;
        let many: LitStr = input.parse()?;

        Ok(Self {
            count,
            one,
            few,
            many,
        })
    }
}

/// Код выражения: одна из трёх форм по последним цифрам числа.
fn expand_plural(plural: Plural) -> TokenStream2 {
    let Plural {
        count,
        one,
        few,
        many,
    } = plural;

    quote! {
        {
            let count = (#count) as ::core::primitive::i64;
            let last = count % 10;
            let tens = count % 100;
            if last == 1 && tens != 11 {
                #one
            } else if (2..=4).contains(&last) && !(12..=14).contains(&tens) {
                #few
            } else {
                #many
            }
        }
    }
}
