# Проект модуля 14. «Derive-макрос проверки данных»

**Модуль:** 14. Макросы · **Проект**  
**Предыдущий урок:** [14.6. Качество макросов](06-quality.md) · **Дальше:** [Экзамен по модулю 14](exam.md)

## Постановка

Напишите `derive(Validate)` — макрос, который избавляет от ручных проверок полей. Пользователь библиотеки описывает правила атрибутами над полями, а макрос порождает метод `validate`:

```rust,ignore
#[derive(Validate)]
struct Order {
    #[validate(range(min = 1, max = 1000))]
    quantity: u32,
    #[validate(length(min = 1, max = 64))]
    customer: String,
    note: String,
}

let order = Order {
    quantity: 0,
    customer: String::from("Анна"),
    note: String::new(),
};

assert_eq!(
    order.validate(),
    Err(String::from("поле `quantity`: число вне диапазона (min = 1, max = 1000)")),
);
```

Листинг помечен `ignore`: макрос `Validate` появится только к концу проекта.

Без макроса такие проверки пишут руками в каждом методе, который принимает данные, и повторяют для каждой новой структуры. Макрос берёт повторение на себя: правило читается одним атрибутом, а проверка совпадает с ним автоматически.

```text
project
|-- Cargo.toml           рабочее пространство: два крейта
|-- validate_derive      крейт макроса
|   |-- Cargo.toml
|   `-- src
|       `-- lib.rs       точка входа, логика, юнит-тесты
`-- validate             библиотека для пользователя
    |-- Cargo.toml
    |-- src
    |   `-- lib.rs       переэкспорт макроса, тип-пример, док-тест
    `-- tests
        `-- order.rs     интеграционные тесты
```

Проект собирает приёмы всего модуля:

- строение derive-макроса: точка входа, разбор входа в `DeriveInput`, обход полей (урок 14.4);
- вспомогательный атрибут `#[validate(…)]` и разбор его содержимого (уроки 14.4 и 14.5);
- сборка кода через `quote!` и полные пути `::core` и `::std` в порождённом коде (урок 14.3);
- три слоя тестов: юнит-тесты логики, док-тест и интеграционные тесты (урок 14.6).

Главная идея проекта: **логика макроса — чистая функция.** Точка входа только разбирает вход и превращает ошибку в сообщение компилятора, а остальное делает функция `expand`: получает разобранную структуру и возвращает поток токенов или ошибку. Такую функцию проверяют обычными юнит-тестами — без запуска компилятора.

## Что понадобится

- Крейты `syn`, `quote` и `proc-macro2` — как в уроках 14.3–14.6.
- Рабочее пространство из двух крейтов: макрос нельзя вызвать в крейте, где он определён, поэтому для примера и интеграционных тестов нужен второй крейт (уроки 8.5 и 14.3).

## Как работать

Проект — задача с критериями готовности, а не пошаговый разбор. Сначала попробуйте сами: создайте папку проекта, а в ней — два крейта командами `cargo new --lib validate_derive` и `cargo new --lib validate`, добавьте корневой `Cargo.toml` рабочего пространства и реализуйте макрос по этапам. Если застряли — читайте этапы: на каждом объяснено устройство соответствующей части. Готовые файлы лежат в папке `project/`; заглядывайте в них, когда собственная версия уже написана. После каждого этапа запускайте `cargo test --workspace`.

Критерии готовности:

- `cargo test --workspace` проходит юнит-тесты крейта макроса, док-тест и интеграционные тесты библиотеки;
- неправильное правило (`#[validate(weight(max = 1))]`) не компилируется, и ошибка называет `weight`;
- `cargo clippy --workspace --all-targets -- -D warnings` молчит;
- `cargo fmt --check` молчит.

## Устройство

Работа разделена между двумя крейтами:

| Крейт | Что содержит | Кто им пользуется |
|---|---|---|
| `validate_derive` | макрос `Validate` и его логика | только крейт `validate` |
| `validate` | переэкспорт макроса и тип-пример `Order` | пользователь библиотеки |

Пользователю не нужно знать о внутреннем крейте: `validate` подключает его зависимостью и переэкспортирует макрос строкой `pub use validate_derive::Validate;`. Так же устроен `serde`: макросы `Serialize` и `Deserialize` живут в крейте `serde_derive`, а `serde` с включённой возможностью `derive` отдаёт их наружу.

Язык правил маленький:

| Правило | Что проверяет | Параметры |
|---|---|---|
| `range(min = …, max = …)` | `min <= поле && поле <= max` | числа; любой из двух параметров можно опустить |
| `length(min = …, max = …)` | то же для `поле.chars().count()` | строки: считаются символы, а не байты |

Границы включительные: `range(min = 1, max = 1000)` пропускает и 1, и 1000. Поля без атрибута не проверяются.

Вот что порождает макрос для `Order` (пути сокращены — в настоящем коде они записаны полностью):

```rust,ignore
impl Order {
    pub fn validate(&self) -> Result<(), String> {
        {
            let value = self.quantity;
            if !(1 <= value && value <= 1000) {
                return Err(String::from(
                    "поле `quantity`: число вне диапазона (min = 1, max = 1000)",
                ));
            }
        }
        {
            let value = self.customer.chars().count();
            if !(1 <= value && value <= 64) {
                return Err(String::from(
                    "поле `customer`: длина вне диапазона (min = 1, max = 64)",
                ));
            }
        }
        Ok(())
    }
}
```

В порождённом коде заметны три решения:

- каждая проверка — отдельный блок в фигурных скобках, поэтому переменная `value` в каждой своя;
- сообщение собирается в макросе и попадает в код строковым литералом — во время выполнения нечего форматировать;
- метод возвращает `Result<(), String>` и останавливается на первом сломанном поле.

Логика макроса делится на пять частей:

| Часть | Отвечает за |
|---|---|
| `derive_validate` | точка входа: разобрать вход, вызвать `expand`, превратить ошибку в сообщение компилятора |
| `expand` | обойти поля, собрать проверки, собрать `impl` |
| `named_fields` | достать именованные поля или сообщить, что вход не подходит |
| `rules_of` | выбрать атрибуты `#[validate(…)]` поля и разобрать их в правила |
| `Rule` | одно правило: разбор из потока токенов (`Parse`) и порождение проверки (`check`) |

## Этап 1. Рабочее пространство

Корневой манифест не описывает пакет — только рабочее пространство. Строка `resolver = "3"` задаёт алгоритм выбора зависимостей, соответствующий редакции 2024.

**Файл `Cargo.toml`**

```toml
[workspace]
resolver = "3"
members = ["validate", "validate_derive"]
```

Крейт макроса отличается от обычной библиотеки одной секцией: `[lib] proc-macro = true`. Такой крейт предназначен только для экспорта процедурных макросов.

**Файл `validate_derive/Cargo.toml`**

```toml
[package]
name = "validate_derive"
version = "0.1.0"
edition = "2024"

[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1"
quote = "1"
syn = "3"
```

Возможности `syn` оставлены по умолчанию: для derive-макроса хватает возможности `derive` — она включена по умолчанию и позволяет разбирать вход в `DeriveInput`. Возможности `full` и `extra-traits`, которые нужны были в уроках 14.5 и 14.6, здесь не требуются.

**Файл `validate/Cargo.toml`**

```toml
[package]
name = "validate"
version = "0.1.0"
edition = "2024"

[dependencies]
validate_derive = { path = "../validate_derive" }
```

## Этап 2. Крейт макроса

Вся логика — в одном файле; идите по нему сверху вниз.

1. **Точка входа.** Макрос `parse_macro_input!` разбирает вход в `DeriveInput`; если вход не разбирается, он сам возвращает ошибку компиляции. Дальше `expand` получает готовую структуру. Результат `expand` — поток токенов `proc_macro2`; `map(Into::into)` превращает его в `proc_macro::TokenStream`, а `unwrap_or_else` превращает ошибку `syn::Error` в вызов `compile_error!` с указателем на место во входе.
2. **Обход полей.** `expand` проходит по полям в порядке объявления и собирает проверки в вектор. У именованного поля всегда есть имя, поэтому `expect` здесь безопасен. Атрибутов `#[validate(…)]` у поля может быть несколько — `rules_of` собирает правила из всех, сохраняя порядок.
3. **Разбор правила.** `Rule` реализует `Parse`: сначала читается имя правила, затем содержимое скобок — через `syn::parenthesized!` — и разбирается как список пар `имя = число` через запятую. Тип элемента списка — кортеж `(Ident, Token![=], LitInt)`: он уже реализует `Parse`, поэтому отдельная структура для параметра не нужна.
4. **Проверка.** `Rule::check` возвращает код одного блока. Условия границ склеиваются через `&&`: метод `reduce` сворачивает вектор условий в одно выражение. Если параметров нет, правило бессмысленно — это ошибка.
5. **Пути.** В порождённом коде всё записано полностью: `::core::result::Result`, `::std::string::String`. Код добавляется в модуль, где объявлена структура, и строки `use` с этими именами там может не быть (урок 14.3).

**Файл `validate_derive/src/lib.rs`**

```rust,ignore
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
```

Листинг помечен `ignore`: это файл отдельного крейта с типом `proc-macro`, а не самостоятельная программа.

Три места в файле, на которые стоит обратить внимание:

- `syn::Error::new_spanned(&self.kind, …)` привязывает сообщение к токенам правила. Поэтому компилятор подчёркивает само слово `weight`, а не всю структуру.
- `#message` в `quote!` — строка, собранная в макросе. Она попадает в код литералом, и сравнить её с ожидаемой можно обычным `assert_eq!`.
- Юнит-тесты не запускают компилятор: вход собирается из текста, результат `expand` превращается в текст методом `to_string()` и сравнивается с шаблоном, собранным `quote!`.

## Этап 3. Библиотека для пользователя

Здесь нет логики макроса — только то, что видит пользователь:

- переэкспорт `pub use validate_derive::Validate;`: достаточно написать `use validate::Validate;`, и макрос приходит вместе с типами библиотеки;
- тип-пример `Order`: три поля, у двух — правила, у поля `note` их нет;
- док-тест в начале файла — ещё один слой тестов: он проверяет, что макрос работает из чужого крейта.

**Файл `validate/src/lib.rs`**

```rust,ignore
//! Проверка данных макросом `derive(Validate)` — проект Модуля 14.
//!
//! Библиотека показывает, как выглядит крейт с собственным derive-макросом:
//! сам макрос живёт в крейте `validate_derive`, а здесь он подключён
//! зависимостью и переэкспортирован. Пользователю достаточно написать
//! `use validate::Validate;`.
//!
//! ```
//! use validate::Validate;
//!
//! #[derive(Validate)]
//! struct Report {
//!     #[validate(range(min = 0, max = 100))]
//!     load: u8,
//! }
//!
//! let report = Report { load: 150 };
//!
//! assert_eq!(
//!     report.validate(),
//!     Err(String::from("поле `load`: число вне диапазона (min = 0, max = 100)"))
//! );
//! ```

pub use validate_derive::Validate;

/// Заказ интернет-магазина — пример типа с правилами проверки.
#[derive(Debug, Validate)]
pub struct Order {
    /// Число единиц товара: от 1 до 1000.
    #[validate(range(min = 1, max = 1000))]
    pub quantity: u32,

    /// Имя покупателя: от 1 до 64 символов.
    #[validate(length(min = 1, max = 64))]
    pub customer: String,

    /// Комментарий к заказу: правил нет, поле может быть пустым.
    pub note: String,
}

impl Order {
    /// Создаёт заказ без комментария.
    pub fn new(quantity: u32, customer: impl Into<String>) -> Self {
        Self {
            quantity,
            customer: customer.into(),
            note: String::new(),
        }
    }
}
```

В док-тесте `load: 150` выходит за диапазон от 0 до 100, поэтому `validate` возвращает ошибку с готовым сообщением.

## Этап 4. Интеграционные тесты

Интеграционные тесты работают через открытый интерфейс: создают заказы и проверяют результат `validate`. Каждый тест проверяет одно обещание:

- границы: 1000 единиц проходят, 0 и 1001 — нет;
- символы: имя из 64 букв «я» проходит, из 65 — нет, хотя в байтах это 128 и 130;
- порядок: у заказа с двумя ошибками сообщение называет `quantity` — поля проверяются по порядку объявления;
- отдельные параметры: у `Profile` встречаются правила только с `max` и только с `min`, а диапазон от 0 до 1 проверяет дробное число.

**Файл `validate/tests/order.rs`**

```rust,ignore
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
```

## Этап 5. Прогон

```console
$ cargo test --workspace
```

Тесты идут тремя группами: юнит-тесты крейта `validate_derive`, док-тест библиотеки `validate` и её интеграционные тесты. Каждая группа заканчивается строкой `test result: ok`.

Теперь сломайте атрибут — замените `range` на `weight` у поля `quantity` — и запустите проверку:

```console
$ cargo check
error: неизвестное правило `weight`: ожидается `range` или `length`
```

Ошибка появилась при компиляции, до всяких тестов: в этом и состоит смысл макроса. Опечатка в параметре — например, `min = "1"` вместо `min = 1` — тоже останавливает компиляцию с указателем внутрь атрибута: содержимое скобок не разбирается как `имя = число`. Верните `range` и `1`.

Порождённый код целиком показывает команда `cargo +nightly expand`, запущенная из папки `validate` (урок 14.2).

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --workspace --all-targets -- -D warnings
$ cargo test --workspace
```

Проект засчитан, если первые две команды молчат, а каждая группа тестов заканчивается строкой `test result: ok`. Проверьте руками:

- граница: заказ на 1000 единиц проходит, на 1001 — нет;
- символы: имя из 64 букв «я» проходит, из 65 — нет;
- порядок: у заказа с ошибками в двух полях сообщение называет первое поле;
- указатель: замена `range` на `weight` даёт ошибку, в которой подчёркнуто само слово `weight`.

## Справочная реализация

Готовый проект — в папке `project/`: два крейта, девять юнит-тестов логики макроса, док-тест и одиннадцать интеграционных тестов.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Derive-макросы и вспомогательные атрибуты | [Справочник: «Derive macros»](https://doc.rust-lang.org/reference/procedural-macros.html#the-proc_macro_derive-attribute) · [«Derive macro helper attributes»](https://doc.rust-lang.org/reference/procedural-macros.html#derive-macro-helper-attributes) |
| Разбор входа и атрибутов | [`DeriveInput`](https://docs.rs/syn/latest/syn/struct.DeriveInput.html) · [`Attribute::parse_args_with`](https://docs.rs/syn/latest/syn/struct.Attribute.html#method.parse_args_with) · [`Parse`](https://docs.rs/syn/latest/syn/parse/trait.Parse.html) · [`parenthesized!`](https://docs.rs/syn/latest/syn/macro.parenthesized.html) |
| Сборка кода | [`quote!`](https://docs.rs/quote/latest/quote/macro.quote.html) · [`Punctuated`](https://docs.rs/syn/latest/syn/punctuated/struct.Punctuated.html) |
| Тестирование макросов | [syn: тестирование](https://docs.rs/syn/latest/syn/index.html#testing) · [Репозиторий trybuild](https://github.com/dtolnay/trybuild) · [cargo-expand](https://github.com/dtolnay/cargo-expand) |
| Символы и рабочие пространства | [`String::chars`](https://doc.rust-lang.org/std/string/struct.String.html#method.chars) · [Книга, гл. 14.3](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html) ([перевод](https://doc.rust-lang.ru/book/ch14-03-cargo-workspaces.html)) · [Справочник Cargo: «Workspaces»](https://doc.rust-lang.org/cargo/reference/workspaces.html) · [«Feature resolver»](https://doc.rust-lang.org/cargo/reference/resolver.html) |

## Задания для самостоятельного расширения

1. **Ui-тесты.** Подключите `trybuild` как зависимость для тестов крейта `validate` и опишите три случая: неизвестное правило, неизвестный параметр, макрос на перечислении. Подсказка: файлы `.stderr` появляются при первом запуске — как в уроке 14.6.
2. **Все ошибки сразу.** Сейчас `validate` останавливается на первом сломанном поле. Пусть метод возвращает `Result<(), Vec<String>>` со списком всех проблем. Подсказка: замените `return Err(…)` на `errors.push(…)`, а в конце метода выбор между `Ok` и `Err` делайте по `errors.is_empty()`.
3. **Значение в сообщении.** Добавьте в текст фактическое значение: «поле `quantity`: 0 вне диапазона (min = 1, max = 1000)». Подсказка: значение известно только при выполнении, поэтому строку придётся собирать в порождённом коде — `::std::format!` вместо литерала.
4. **Обобщённые структуры.** Поддержите `struct Sample<T>`, у которого поле `items: Vec<T>` проверяется правилом `length`. Подсказка: заголовок порождённого блока получится из `input.generics.split_for_impl()` — как в уроке 14.4.
5. **Своя проверка.** Правило `#[validate(with(is_even))]` порождает условие `is_even(&self.поле)`. Подсказка: параметр теперь не число, а имя функции — `Ident` вместо `LitInt`; останется собрать из параметров вектор вызовов и соединить их через `&&`.
