//! Эталонные решения задач урока 9.6.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_06`.

use std::marker::PhantomData;

/// Дверь закрыта.
pub struct Closed;

/// Дверь открыта.
pub struct Open;

/// Дверь со статусом.
pub struct Door<S> {
    name: String,
    state: S,
}

impl Door<Closed> {
    /// Создаёт закрытую дверь.
    pub fn closed(name: impl Into<String>) -> Self {
        Door {
            name: name.into(),
            state: Closed,
        }
    }

    /// Задача 1. Переход забирает значение и подставляет новое состояние.
    pub fn open(self) -> Door<Open> {
        Door {
            name: self.name,
            state: Open,
        }
    }
}

impl Door<Open> {
    /// Задача 1.
    pub fn close(self) -> Door<Closed> {
        Door {
            name: self.name,
            state: Closed,
        }
    }
}

impl<S> Door<S> {
    /// Название двери.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Документ в разработке.
pub struct Draft;

/// Документ проверен.
pub struct Reviewed;

/// Документ опубликован.
pub struct Published;

/// Документ со статусом.
pub struct Document<S> {
    text: String,
    state: S,
}

impl Document<Draft> {
    /// Создаёт черновик.
    pub fn draft(text: impl Into<String>) -> Self {
        Document {
            text: text.into(),
            state: Draft,
        }
    }

    /// Задача 2. Неудачный переход возвращает ошибку.
    pub fn review(self) -> Result<Document<Reviewed>, String> {
        if self.text.is_empty() {
            return Err(String::from("пустой документ"));
        }
        Ok(Document {
            text: self.text,
            state: Reviewed,
        })
    }
}

impl Document<Reviewed> {
    /// Задача 2.
    pub fn publish(self) -> Document<Published> {
        Document {
            text: self.text,
            state: Published,
        }
    }
}

impl<S> Document<S> {
    /// Текст документа.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Готовый запрос.
pub struct Query {
    table: String,
    filter: Option<String>,
    limit: Option<usize>,
}

impl Query {
    /// Создаёт построитель запроса.
    pub fn builder(table: impl Into<String>) -> QueryBuilder {
        QueryBuilder {
            table: table.into(),
            filter: None,
            limit: None,
        }
    }

    /// Текст запроса на SQL.
    pub fn sql(&self) -> String {
        let mut text = format!("SELECT * FROM {}", self.table);
        if let Some(condition) = &self.filter {
            text.push_str(" WHERE ");
            text.push_str(condition);
        }
        if let Some(count) = self.limit {
            text.push_str(" LIMIT ");
            text.push_str(&count.to_string());
        }
        text
    }
}

/// Построитель запроса.
pub struct QueryBuilder {
    table: String,
    filter: Option<String>,
    limit: Option<usize>,
}

impl QueryBuilder {
    /// Задача 3. Потребляющий построитель: каждый метод возвращает self.
    pub fn filter(mut self, condition: impl Into<String>) -> Self {
        self.filter = Some(condition.into());
        self
    }

    /// Задача 3.
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = Some(count);
        self
    }

    /// Задача 3. Поля переносятся без клонирования.
    pub fn build(self) -> Query {
        Query {
            table: self.table,
            filter: self.filter,
            limit: self.limit,
        }
    }
}

/// Получатель ещё не указан.
pub struct NoRecipient;

/// Письмо готово.
pub struct Ready;

/// Письмо со статусом.
pub struct Mail<S> {
    to: Option<String>,
    subject: String,
    marker: PhantomData<S>,
}

impl Mail<NoRecipient> {
    /// Создаёт письмо без получателя.
    pub fn draft() -> Self {
        Mail {
            to: None,
            subject: String::new(),
            marker: PhantomData,
        }
    }

    /// Задача 4. Обязательный шаг переводит письмо в состояние Ready.
    pub fn to(self, address: impl Into<String>) -> Mail<Ready> {
        Mail {
            to: Some(address.into()),
            subject: self.subject,
            marker: PhantomData,
        }
    }
}

impl<S> Mail<S> {
    /// Задача 4. Необязательная настройка не меняет состояние.
    pub fn subject(mut self, text: impl Into<String>) -> Self {
        self.subject = text.into();
        self
    }
}

impl Mail<Ready> {
    /// Кому и о чём.
    pub fn summary(self) -> String {
        format!(
            "кому: {}, тема: {}",
            self.to.unwrap_or_default(),
            self.subject
        )
    }
}

/// В заказе нет товаров.
pub struct Empty;

/// В заказе есть товары.
pub struct WithItems;

/// Заказ со статусом.
pub struct Order<S> {
    items: Vec<String>,
    total: u32,
    state: S,
}

impl Order<Empty> {
    /// Создаёт пустой заказ.
    pub fn empty() -> Self {
        Order {
            items: Vec::new(),
            total: 0,
            state: Empty,
        }
    }

    /// Задача 5 со звёздочкой. Первый товар меняет состояние.
    pub fn add(self, item: impl Into<String>, price: u32) -> Order<WithItems> {
        Order {
            items: vec![item.into()],
            total: price,
            state: WithItems,
        }
    }
}

impl Order<WithItems> {
    /// Задача 5 со звёздочкой. Следующие товары состояние сохраняют.
    pub fn add(mut self, item: impl Into<String>, price: u32) -> Self {
        self.items.push(item.into());
        self.total += price;
        self
    }

    /// Задача 5 со звёздочкой.
    pub fn receipt(self) -> String {
        format!("товары: {}; сумма: {}", self.items.join(", "), self.total)
    }
}

#[cfg(test)]
#[path = "../lesson_06_tests.rs"]
mod tests;
