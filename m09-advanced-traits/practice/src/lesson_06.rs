//! Задачи урока 9.6. Шаблоны со статусами.
//!
//! Проверка из папки `practice`: `cargo test lesson_06`.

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

    /// Задача 1. Открывает дверь.
    pub fn open(self) -> Door<Open> {
        // TODO: решите задачу 1
        todo!()
    }
}

impl Door<Open> {
    /// Задача 1. Закрывает дверь.
    pub fn close(self) -> Door<Closed> {
        // TODO: решите задачу 1
        todo!()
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

    /// Задача 2. Отправляет на проверку; пустой документ отклоняется.
    pub fn review(self) -> Result<Document<Reviewed>, String> {
        // TODO: решите задачу 2
        todo!()
    }
}

impl Document<Reviewed> {
    /// Задача 2. Публикует документ.
    pub fn publish(self) -> Document<Published> {
        // TODO: решите задачу 2
        todo!()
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
    /// Задача 3. Добавляет условие.
    #[allow(unused_variables, unused_mut)]
    pub fn filter(mut self, condition: impl Into<String>) -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// Задача 3. Ограничивает число строк.
    #[allow(unused_variables, unused_mut)]
    pub fn limit(mut self, count: usize) -> Self {
        // TODO: решите задачу 3
        todo!()
    }

    /// Задача 3. Собирает запрос.
    pub fn build(self) -> Query {
        // TODO: решите задачу 3
        todo!()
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

    /// Задача 4. Указывает получателя.
    #[allow(unused_variables)]
    pub fn to(self, address: impl Into<String>) -> Mail<Ready> {
        // TODO: решите задачу 4
        todo!()
    }
}

impl<S> Mail<S> {
    /// Задача 4. Задаёт тему; состояние не меняет.
    #[allow(unused_variables, unused_mut)]
    pub fn subject(mut self, text: impl Into<String>) -> Self {
        // TODO: решите задачу 4
        todo!()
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

    /// Задача 5 со звёздочкой. Добавляет первый товар.
    #[allow(unused_variables)]
    pub fn add(self, item: impl Into<String>, price: u32) -> Order<WithItems> {
        // TODO: решите задачу 5
        todo!()
    }
}

impl Order<WithItems> {
    /// Задача 5 со звёздочкой. Добавляет следующий товар.
    #[allow(unused_variables, unused_mut)]
    pub fn add(mut self, item: impl Into<String>, price: u32) -> Self {
        // TODO: решите задачу 5
        todo!()
    }

    /// Задача 5 со звёздочкой. Текст чека: «товары: …; сумма: N».
    pub fn receipt(self) -> String {
        // TODO: решите задачу 5
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_06_tests.rs"]
mod tests;
