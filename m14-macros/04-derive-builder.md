# 14.4. Derive-макрос

**Модуль:** 14. Макросы · **Урок 4 из 6**  
**Предыдущий урок:** [14.3. Процедурные макросы](03-proc-macros.md) · **Следующий урок:** [14.5. Атрибутные и функциональные макросы](05-attribute-macros.md)

## Цель урока

После этого урока вы сможете:

- объяснять, что получает на вход derive-макрос и куда попадает его результат;
- читать вход макроса: типы `DeriveInput`, `Data`, `Fields` и `Field` крейта `syn`;
- выводить простые методы для структуры и перечисления: от имени типа до списка полей;
- написать `derive(Builder)`, который порождает строителя с методами-сеттерами и `build`;
- объявлять и разбирать вспомогательные атрибуты вроде `#[builder(default)]` и сообщать об ошибках через `syn::Error`.

## Теория

### Как работает `derive`

Вы пишете `#[derive(Builder)]` над структурой — компилятор находит derive-макрос с именем `Builder` и вызывает его функцию, передавая ей токены этой структуры. Функция возвращает новые элементы кода, и компилятор дописывает их после структуры в том же модуле.

Объявляется derive-макрос почти так же, как функциональный, только атрибут другой:

```rust,ignore
use proc_macro::TokenStream;

#[proc_macro_derive(Builder)]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    // …
}
```

Блок помечен `rust,ignore`: это код из крейта с типом `proc-macro`.

Отличия от функционального макроса три:

| | Функциональный | Derive |
|---|---|---|
| Атрибут | `#[proc_macro]` | `#[proc_macro_derive(Имя)]` |
| Что приходит на вход | токены внутри скобок вызова `my_macro!(…)` | токены всего типа: структуры, перечисления или объединения |
| Что происходит с результатом | заменяет вызов | дописывается после типа |

Как и функциональный, derive-макрос можно использовать только из другого крейта — через `use my_macros::Builder;`.

### Вход макроса: `DeriveInput`

Крейт `syn` разбирает вход в структуру `DeriveInput`:

```rust,ignore
let input = syn::parse_macro_input!(input as DeriveInput);
```

Для структуры `struct Config { host: String, port: u16 }` дерево выглядит так:

```text
DeriveInput
    ident      Config                      имя типа
    generics   пусто                       параметры вроде <T>
    data       Struct
                   fields     Named
                                  named    host: String, port: u16
```

Типы, из которых оно собрано:

| Тип | Что содержит |
|---|---|
| `DeriveInput` | `ident`, `generics`, `data` |
| `Data` | `Struct(DataStruct)`, `Enum(DataEnum)` или `Union(DataUnion)` |
| `DataStruct` | `fields` |
| `DataEnum` | `variants` — варианты через запятую |
| `Fields` | `Named(FieldsNamed)`, `Unnamed(FieldsUnnamed)` или `Unit` |
| `FieldsNamed` | `named` — поля через запятую |
| `Field` | `ident` — имя, `ty` — тип, `attrs` — атрибуты поля |

`Fields` различает три случая: именованные поля (`struct Config { … }`), поля без имён (`struct Pair(i32, i32)`) и отсутствие полей (`struct Marker;`). Поэтому у `Field` имя имеет тип `Option<Ident>`: у поля кортежной структуры его нет.

К перечислениям `data` приводит другим путём: `Data::Enum(data)`, а у `data.variants` есть `variants.iter()`. У каждого варианта есть `ident`.

### Ошибки: макрос сообщает, а не паникует

Не всякий вход макрос умеет обрабатывать: строителя нельзя построить для перечисления. О таких случаях сообщают через `syn::Error` — тогда автор крейта увидит ошибку компиляции с указателем на свой код:

```rust,ignore
return syn::Error::new_spanned(&input, "Builder выводится только для структур")
    .to_compile_error()
    .into();
```

Блок помечен `rust,ignore`: это строка из функции процедурного макроса.

`new_spanned` запоминает, к каким токенам относится ошибка, а `to_compile_error` превращает её в вызов `compile_error!`. Удобная схема для всех derive-макросов: логика возвращает `syn::Result`, а точка входа превращает ошибку в сообщение компилятора — так сделано в решениях этого урока.

### Шаблон «строитель»

У структуры много полей, и задавать их в конструкторе неудобно: аргументы легко перепутать, а необязательные поля заставляют писать `None` снова и снова. Шаблон **строитель** (builder) решает это:

1. Рядом со структурой появляется тип `ConfigBuilder` с теми же полями, но завёрнутыми в `Option`.
2. У строителя есть по методу на каждое поле; каждый метод сохраняет значение и возвращает `self` — методы можно вызывать цепочкой.
3. Метод `build` собирает настоящую структуру и сообщает, если какое-то поле не задано.

По сути, на каждое поле приходится четыре одинаковых шага: поле строителя, `None` в конструкторе, сеттер и строка в `build`. При двадцати полях строитель вручную занимает сотню строк и рассыпается при любом изменении структуры. Derive-макрос пишет его за вас.

### Что порождает макрос

Для `struct Config { host: String, port: u16 }` макрос должен выдать три элемента:

| Элемент | Зачем |
|---|---|
| `pub struct ConfigBuilder { host: Option<String>, port: Option<u16> }` | хранит заданные значения |
| `impl Config { pub fn builder() -> ConfigBuilder }` | открывает доступ к строителю |
| `impl ConfigBuilder { сеттеры, build }` | наполняет и собирает |

Имена в порождённом коде ищутся в месте вызова, как в любом процедурном макросе, поэтому пути пишут полностью: `::std::option::Option`, `::core::result::Result`.

Чтобы собрать имя строителя из имени структуры, нужен новый идентификатор: `format_ident!("{}Builder", name)`. Склейка `#name Builder` в шаблоне дала бы два токена с пробелом.

### Вспомогательные атрибуты

Настоящие derive-макросы настраиваются: у крейта `serde` это `#[serde(rename = "…")]`, у `clap` — `#[arg(short, long)]` (оба крейта — тема Модуля 15). Такие атрибуты называются **вспомогательными** (helper attributes). Чтобы макрос мог их видеть, их имена перечисляют в объявлении:

```rust,ignore
#[proc_macro_derive(Builder, attributes(builder))]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    // …
}
```

Блок помечен `rust,ignore`: это объявление из крейта с типом `proc-macro`.

Без `attributes(builder)` запись `#[builder(default)]` над полем стала бы ошибкой компиляции: компилятор не знает такого атрибута. С ним атрибут становится «инертным» — на код не влияет, но доступен макросу в поле `attrs` каждого поля.

Разбирают его так: перебрать атрибуты поля, найти с нужным путём и прочитать содержимое:

```rust,ignore
for attr in &field.attrs {
    if attr.path().is_ident("builder") {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("default") {
                Ok(())
            } else {
                Err(meta.error("ожидается `default`"))
            }
        })?;
    }
}
```

Блок помечен `rust,ignore`: это фрагмент из функции процедурного макроса.

- `attr.path().is_ident("builder")` отбирает атрибуты `#[builder(…)]`.
- `parse_nested_meta` разбирает содержимое скобок по обычным правилам атрибутов и вызывает замыкание для каждого элемента внутри — здесь элемент один, `default`.
- `meta.error` создаёт ошибку с указателем именно на непонятный элемент; `?` передаёт её наружу.

### Обобщённые параметры

Если структура объявлена с параметрами — `struct Pair<T> { first: T, second: T }` — у порождённого `impl` должны быть те же параметры и те же ограничители. `syn` делит `generics` на три части одним методом:

```rust,ignore
let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

quote! {
    impl #impl_generics ::core::fmt::Debug for #name #ty_generics #where_clause {
        // …
    }
}
```

Блок помечен `rust,ignore`: это фрагмент из функции процедурного макроса.

Для `Pair<T>` получится `impl<T> ::core::fmt::Debug for Pair<T>`. В задачах этого урока структур с параметрами нет, но в настоящих библиотеках без этого метода не обойтись.

## Примеры

Как и в прошлом уроке, блоки помечены `rust,ignore`: код макросов живёт в отдельном крейте. Результат вызова описан в тексте.

### Пример 1. Самый маленький derive

Макрос `ConstName` дописывает рядом с типом константу с его именем.

```rust,ignore
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::{DeriveInput, LitStr};

#[proc_macro_derive(ConstName)]
pub fn derive_const_name(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let text = LitStr::new(&name.to_string().to_uppercase(), Span::call_site());
    let constant = format_ident!("{}_NAME", name.to_string().to_uppercase());

    quote! {
        pub const #constant: &str = #text;
    }
    .into()
}
```

Вызов в крейте-потребителе:

```rust,ignore
use my_macros::ConstName;

#[derive(ConstName)]
struct Report;

fn main() {
    println!("{}", REPORT_NAME);
}
```

Программа напечатает `REPORT`: после структуры появилась константа `pub const REPORT_NAME: &str = "REPORT";`.

Разберите по строкам:

- `#[proc_macro_derive(ConstName)]` — имя в скобках станет именем макроса: `#[derive(ConstName)]` и `use my_macros::ConstName;`.
- `input as DeriveInput` — вход разбирается как тип с данными: имя, параметры, поля.
- `LitStr::new(…)` — из имени получается строковый литерал `"REPORT"`.
- `format_ident!("{}_NAME", …)` — из него собирается новый идентификатор `REPORT_NAME`.
- `quote! { pub const #constant: &str = #text; }` — единственный порождённый элемент.

### Пример 2. `derive(Builder)`

Макрос порождает строителя для структуры с именованными полями.

```rust,ignore
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields};

#[proc_macro_derive(Builder)]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let builder_name = format_ident!("{}Builder", name);

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return syn::Error::new_spanned(&input, "нужны именованные поля")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(&input, "нужна структура")
                .to_compile_error()
                .into();
        }
    };

    let names = fields
        .iter()
        .filter_map(|field| field.ident.clone())
        .collect::<Vec<_>>();
    let types = fields.iter().map(|field| &field.ty).collect::<Vec<_>>();
    let messages = names
        .iter()
        .map(|name| format!("поле `{name}` не задано"))
        .collect::<Vec<_>>();

    quote! {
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
                        #names: self.#names.ok_or(#messages)?,
                    )*
                })
            }
        }
    }
    .into()
}
```

Вызов в крейте-потребителе:

```rust,ignore
use my_macros::Builder;

#[derive(Builder)]
struct Config {
    host: String,
    port: u16,
}

fn main() {
    let config = Config::builder()
        .host(String::from("localhost"))
        .port(8080)
        .build()
        .expect("все поля заданы");

    println!("{}:{}", config.host, config.port);
}
```

Программа напечатает `localhost:8080`.

Разберите по строкам:

- Два вложенных `match` отбирают то, что макрос умеет: структуру с именованными полями. Остальное превращается в сообщение компилятора с указателем на вход.
- `names`, `types`, `messages` — три списка одной длины: имя поля, его тип и текст ошибки для поля. Длина одинакова, потому что все три собраны из одного перебора `fields.iter()`; только так их можно использовать в одном повторении `quote!`.
- Четыре повторения `#( … )*` — те самые четыре шага на каждое поле из теории.
- `ok_or(#messages)?` — если поле не задано, `build` возвращает `Err` с сообщением этого поля.

### Пример 3. Вспомогательный атрибут

Пусть поле с атрибутом `#[builder(default)]` не обязательно: если значение не задано, берётся значение по умолчанию. В объявление добавляется `attributes(builder)`, а выражение для `build` выбирается для каждого поля отдельно:

```rust,ignore
let value = if is_default(field)? {
    quote! { self.#field_name.unwrap_or_default() }
} else {
    let message = format!("поле `{field_name}` не задано");
    quote! { self.#field_name.ok_or(#message)? }
};
```

Функция `is_default` перебирает атрибуты поля:

```rust,ignore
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
```

Теперь строителю не хватает значений:

```rust,ignore
use my_macros::Builder;

#[derive(Builder)]
struct Config {
    host: String,
    #[builder(default)]
    port: u16,
}

fn main() {
    let config = Config::builder()
        .host(String::from("localhost"))
        .build()
        .expect("host задан");

    println!("{}:{}", config.host, config.port);
}
```

Программа напечатает `localhost:0`: порт не задан, и `unwrap_or_default` подставил нуль.

Разберите по строкам:

- `attributes(builder)` — без него атрибут над полем не прошёл бы компиляцию.
- `is_default(field)?` — ошибка в атрибуте, например `#[builder(dfault)]`, сразу превращается в сообщение компилятора.
- `self.#field_name.unwrap_or_default()` — для необязательного поля; тип поля должен реализовывать `Default`.
- Список `values` из таких выражений подставляется в `build` вместо `ok_or(#messages)?` из примера 2.

## Практика

Задачи этого урока — в `m14-macros/practice/derive/src/tasks.rs`: функции `derive_type_name`, `derive_field_names`, `derive_variant_names`, `derive_describe` и `derive_builder`. Точки входа уже описаны в `lib.rs`. Тесты лежат в основном крейте — в `src/lesson_04_tests.rs` и `src/lesson_04_star_tests.rs`. Проверка — из папки `m14-macros/practice`: `cargo test lesson_04`.

Заглушки задач 1–4 возвращают методы с неверным результатом: тесты собираются и падают, пока задача не решена. Задача 5 устроена иначе: её заглушка возвращает пустой поток, и тесты задачи 5 не компилируются. Поэтому они включаются функцией крейта `star`:

```console
$ cargo test lesson_04
$ cargo test --features star lesson_04
```

Первая команда проверяет задачи 1–4, вторая — все пять, и её запускают, когда задача 5 решена.

### Задача 1. Имя типа

Напишите `derive(TypeName)`: для любого типа — структуры, перечисления, объединения — выводит метод `type_name() -> &'static str`, возвращающий его имя.

**Ожидаемый результат:** `Report::type_name()` даёт `"Report"`.

**Подсказка:** имя лежит в `input.ident`. Превратите его в строку методом `to_string()` и соберите строковый литерал `LitStr::new(…)`, как в примере 1.

### Задача 2. Имена полей

Напишите `derive(FieldNames)`: выводит метод `field_names() -> Vec<&'static str>` со списком имён полей в порядке объявления. Для перечисления, объединения и структуры без именованных полей макрос сообщает об ошибке через `syn::Error`.

**Ожидаемый результат:** для `struct Point { x: i32, y: i32 }` метод даёт `["x", "y"]`.

**Подсказка:** два вложенных `match`, как в примере 2. Список строк подставляется в шаблон повторением `#(#names),*`.

### Задача 3. Имена вариантов

Напишите `derive(VariantNames)`: выводит метод `variant_names() -> Vec<&'static str>` со списком имён вариантов перечисления. Для всего остального — ошибка.

**Ожидаемый результат:** для `enum Color { Red, Green, Blue }` метод даёт `["Red", "Green", "Blue"]`.

**Подсказка:** варианты лежат в `Data::Enum(data).variants`; у каждого варианта есть поле `ident`.

### Задача 4. Описание значений

Напишите `derive(Describe)`: выводит метод `describe(&self) -> String`, который перечисляет поля структуры и их значения в виде `имя: значение` через запятую. Значения печатаются так же, как в `Debug`.

**Ожидаемый результат:** для структуры `Sample { sensor: String, value: f64 }` со значениями `"датчик 7"` и `21.5` метод даёт `sensor: "датчик 7", value: 21.5`.

**Подсказка:** шаблонную строку придётся собрать заранее: для каждого поля добавьте `имя: {:?}`, объедините через `", "` и превратите в `LitStr`. В `quote!` получится `::std::format!(#pattern, #(#names: self.#names),*)`.

### Задача 5 со звёздочкой. Строитель

Напишите `derive(Builder)` из примеров 2 и 3. Для структуры выводятся: строитель `ИмяBuilder`, конструктор `Имя::builder()`, по сеттеру на каждое поле и метод `build`, который возвращает `Result<Имя, String>`. Если обязательное поле пропущено, сообщение ошибки — ``поле `имя` не задано``. Поле с атрибутом `#[builder(default)]` необязательное: без значения берётся значение по умолчанию.

**Ожидаемый результат:** для структуры `Server { host: String, port: u16, verbose: bool }`, где `verbose` помечен `#[builder(default)]`, сборка без `host` даёт ошибку ``поле `host` не задано``, а сборка без `verbose` даёт структуру с `verbose == false`.

**Подсказка:** соберите для каждого поля три вещи — имя, тип и выражение для `build`, — а затем один шаблон `quote!` с повторениями. Проверку атрибута вынесите в функцию `is_default`.

## Тест

Ответьте на вопросы, не подглядывая в ответы: они в конце урока.

**1.** Что получает derive-макрос на вход?

а) токены внутри скобок вызова макроса  
б) только имя типа  
в) токены типа, над которым написан `#[derive]`  
г) результат работы остальных derive-макросов из того же атрибута

**2.** Куда попадает результат derive-макроса?

а) новые элементы дописываются после типа в том же модуле  
б) тип заменяется порождёнными элементами  
в) элементы добавляются в корень крейта  
г) результат вставляется внутрь типа

**3.** Во что разбирается `struct Point { x: i32 }`?

а) `Data::Enum`, внутри `Fields::Unnamed`  
б) `Data::Struct`, внутри `Fields::Unit`  
в) `Data::Union`, внутри `Fields::Named`  
г) `Data::Struct`, внутри `Fields::Named`

**4.** Почему у `Field` имя имеет тип `Option<Ident>`?

а) так сложилось исторически: раньше имена были строками  
б) у поля кортежной структуры имени нет  
в) имя может быть ключевым словом  
г) так требует `quote!`

**5.** Зачем в `#[proc_macro_derive(Builder, attributes(builder))]` указан `attributes(builder)`?

а) чтобы макрос вызывался после остальных  
б) чтобы порождённый код имел атрибут `builder`  
в) чтобы объявить вспомогательный атрибут — иначе `#[builder(default)]` не пройдёт компиляцию  
г) чтобы сеттеры назывались `builder`

**6.** Что делает `syn::Error::new_spanned(&input, "…").to_compile_error()`?

а) паникует с этим текстом  
б) печатает текст в журнал сборки  
в) возвращает пустой поток токенов  
г) превращает ошибку в сообщение компиляции с указателем на вход

**7.** Что означает `#(#names: #types,)*` в шаблоне `quote!`?

а) подстановку первого имени и первого типа  
б) чередование имён и типов в одном выражении  
в) только имена, а типы игнорируются  
г) повторение «имя: тип» через запятую для каждой пары

**8.** Как собрать идентификатор `ConfigBuilder` из имени типа `Config`?

а) склеить в шаблоне: `#name Builder`  
б) `format_ident!("{}Builder", name)`  
в) `name + "Builder"`  
г) `LitStr::new("ConfigBuilder", span)`

**9.** Что делает `build`, если обязательное поле не задано?

а) возвращает `Err` с сообщением этого поля  
б) паникует  
в) подставляет значение по умолчанию  
г) пропускает поле

**10.** Перечислите элементы, которые порождает `derive(Builder)` для структуры `Config`.

## Итоги

### Шпаргалка

| Что нужно | Как сделать |
|---|---|
| Объявить derive-макрос | `#[proc_macro_derive(Имя)] pub fn name(input: TokenStream) -> TokenStream` |
| Разобрать вход | `syn::parse_macro_input!(input as DeriveInput)` |
| Имя типа, параметры | `input.ident`, `input.generics` |
| Поля структуры | `Data::Struct(data)` → `Fields::Named(fields)` → `fields.named.iter()` |
| Варианты перечисления | `Data::Enum(data)` → `data.variants.iter()` |
| Вспомогательный атрибут | `attributes(имя)` в объявлении; `attr.path().is_ident(…)` и `attr.parse_nested_meta(…)` |
| Новое имя | `format_ident!("{}Builder", name)` |
| Ошибка макроса | `syn::Error::new_spanned(&input, "…").to_compile_error()` |
| Параметры в `impl` | `let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();` |

### Что вы теперь умеете

- [ ] объяснять, что получает на вход derive-макрос и куда попадает его результат;
- [ ] читать вход макроса: типы `DeriveInput`, `Data`, `Fields` и `Field` крейта `syn`;
- [ ] выводить простые методы для структуры и перечисления: от имени типа до списка полей;
- [ ] написать `derive(Builder)`, который порождает строителя с методами-сеттерами и `build`;
- [ ] объявлять и разбирать вспомогательные атрибуты вроде `#[builder(default)]` и сообщать об ошибках через `syn::Error`, находить тему урока в официальной документации.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| Derive-макросы в книге | [Книга, «Macros»](https://doc.rust-lang.org/book/ch20-05-macros.html) ([перевод](https://doc.rust-lang.ru/book/ch19-06-macros.html)) |
| Атрибут `derive` и его правила | [Справочник: «Derive»](https://doc.rust-lang.org/reference/attributes/derive.html) · [«Procedural Macros»](https://doc.rust-lang.org/reference/procedural-macros.html) |
| Вход derive-макроса | [`DeriveInput`](https://docs.rs/syn/latest/syn/struct.DeriveInput.html) · [`Data`](https://docs.rs/syn/latest/syn/enum.Data.html) · [`Fields`](https://docs.rs/syn/latest/syn/enum.Fields.html) · [`Field`](https://docs.rs/syn/latest/syn/struct.Field.html) |
| Варианты и параметры | [`DataEnum`](https://docs.rs/syn/latest/syn/struct.DataEnum.html) · [`Generics::split_for_impl`](https://docs.rs/syn/latest/syn/struct.Generics.html#method.split_for_impl) |
| Вспомогательные атрибуты | [`Attribute`](https://docs.rs/syn/latest/syn/struct.Attribute.html) · [`Meta`](https://docs.rs/syn/latest/syn/enum.Meta.html) |
| Ошибки | [`syn::Error`](https://docs.rs/syn/latest/syn/struct.Error.html) |
| Сборка кода | [`quote!`](https://docs.rs/quote/latest/quote/macro.quote.html) · [`format_ident!`](https://docs.rs/quote/latest/quote/macro.format_ident.html) |

---

<details><summary>Ответы на тест</summary>

**1.** в) — derive-макрос получает токены того типа, над которым написан `#[derive]`.

**2.** а) — результат — это новые элементы; компилятор дописывает их после типа в том же модуле.

**3.** г) — это структура с именованными полями: `Data::Struct` и `Fields::Named`.

**4.** б) — у поля кортежной структуры имени нет, поэтому тип — `Option`.

**5.** в) — `attributes(builder)` объявляет вспомогательный атрибут; без него компилятор не знает `#[builder(…)]`.

**6.** г) — ошибка превращается в `compile_error!`: пользователь макроса видит сообщение с указателем на свой код.

**7.** г) — повторение перебирает два списка одной длины и для каждой пары выдаёт `имя: тип` через запятую.

**8.** б) — новый идентификатор собирает `format_ident!`; `#name Builder` дало бы два токена.

**9.** а) — `ok_or(сообщение)?` возвращает `Err` с сообщением этого поля.

**10.** Три элемента: структура строителя с полями в `Option`, метод `Config::builder()`, возвращающий строителя, и блок `impl` строителя с сеттерами и `build`.

</details>
