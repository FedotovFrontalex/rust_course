//! Процедурные макросы практикума Модуля 14.
//!
//! Каждая точка входа — тонкая обёртка: она принимает `TokenStream` от компилятора
//! и передаёт работу модулю `tasks` (ваши решения) или `solutions` (эталонные
//! решения; собираются с функцией `solutions` крейта `m14_derive`). В этом файле
//! точки входа уже описаны — задачи вы решаете в `tasks.rs`.
//!
//! Процедурный макрос нельзя использовать в крейте, где он определён, поэтому тесты
//! лежат в основном крейте — в файлах `src/lesson_03.rs` и следующих.

use proc_macro::TokenStream;

#[cfg(not(feature = "solutions"))]
mod tasks;
#[cfg(feature = "solutions")]
mod solutions;

#[cfg(not(feature = "solutions"))]
use crate::tasks as expand;
#[cfg(feature = "solutions")]
use crate::solutions as expand;

/// Задача 1 урока 14.3. Создаёт функцию `answer`.
#[proc_macro]
pub fn answer(input: TokenStream) -> TokenStream {
    expand::answer(input)
}

/// Задача 2 урока 14.3. Повторяет строку: `repeat!("аб", 3)`.
#[proc_macro]
pub fn repeat(input: TokenStream) -> TokenStream {
    expand::repeat(input)
}

/// Задача 3 урока 14.3. Возвращает текст аргументов строковым литералом.
#[proc_macro]
pub fn describe(input: TokenStream) -> TokenStream {
    expand::describe(input)
}

/// Задача 4 урока 14.3. Возвращает число полей структуры.
#[proc_macro]
pub fn field_count(input: TokenStream) -> TokenStream {
    expand::field_count(input)
}

/// Задача 5 урока 14.3. Возвращает сумму аргументов и их количество.
#[proc_macro]
pub fn sum_and_count(input: TokenStream) -> TokenStream {
    expand::sum_and_count(input)
}

/// Задача 1 урока 14.4. Выводит имя типа: `Report::type_name()`.
#[proc_macro_derive(TypeName)]
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    expand::derive_type_name(input)
}

/// Задача 2 урока 14.4. Выводит список имён полей структуры.
#[proc_macro_derive(FieldNames)]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    expand::derive_field_names(input)
}

/// Задача 3 урока 14.4. Выводит список имён вариантов перечисления.
#[proc_macro_derive(VariantNames)]
pub fn derive_variant_names(input: TokenStream) -> TokenStream {
    expand::derive_variant_names(input)
}

/// Задача 4 урока 14.4. Выводит метод `describe`.
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    expand::derive_describe(input)
}

/// Задача 5 урока 14.4 со звёздочкой. Выводит строителя с методом `builder()`.
///
/// Поле с атрибутом `#[builder(default)]` необязательное: строитель берёт
/// для него значение по умолчанию.
#[proc_macro_derive(Builder, attributes(builder))]
pub fn derive_builder(input: TokenStream) -> TokenStream {
    expand::derive_builder(input)
}

/// Задача 1 урока 14.5. Повторяет элемент: `matrix![0; 2; 3]`.
#[proc_macro]
pub fn matrix(input: TokenStream) -> TokenStream {
    expand::matrix(input)
}

/// Задача 2 урока 14.5. Добавляет функции псевдоним: `#[alias(add)]`.
#[proc_macro_attribute]
pub fn alias(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand::alias(attr, item)
}

/// Задача 3 урока 14.5. Создаёт константы: `constants!(MAX = 300);`.
#[proc_macro]
pub fn constants(input: TokenStream) -> TokenStream {
    expand::constants(input)
}

/// Задача 4 урока 14.5. Вызывает функцию несколько раз: `#[times(3)]`.
#[proc_macro_attribute]
pub fn times(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand::times(attr, item)
}

/// Задача 5 урока 14.5 со звёздочкой. Язык маршрутов: `routes! { home: "/" }`.
#[proc_macro]
pub fn routes(input: TokenStream) -> TokenStream {
    expand::routes(input)
}

/// Задача 2 экзамена. Выводит метод `is_default`; поле с атрибутом
/// `#[is_default(skip)]` не сравнивается со значением по умолчанию.
#[proc_macro_derive(IsDefault, attributes(is_default))]
pub fn derive_is_default(input: TokenStream) -> TokenStream {
    expand::derive_is_default(input)
}

/// Задача 3 экзамена. Выбирает форму слова по числу: `plural!(2, "файл", "файла", "файлов")`.
#[proc_macro]
pub fn plural(input: TokenStream) -> TokenStream {
    expand::plural(input)
}

/// Юнит-тесты задач 1–3 урока 14.6: чистые функции на типах `syn`.
/// Запуск из папки `derive`: `cargo test`.
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
