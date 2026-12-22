//! Типаж источника данных и его реализация на HTTP.
//!
//! Сборщик знает об адресе только то, что его можно скачать и что скачивание
//! может не удаться. Настоящий источник работает на крейте `reqwest`; тесты
//! используют подставной с заранее записанными ответами.

use std::future::Future;

/// Причина, по которой источник не отдал тело ответа.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Сервер ответил с ошибкой; поле — код состояния.
    Status(u16),
    /// Запрос не дошёл или ответ не прочитан: сбой соединения, неверный адрес.
    Transport(String),
}

/// Источник данных: умеет скачать один адрес целиком.
pub trait Fetch {
    /// Скачивает адрес и возвращает тело ответа.
    ///
    /// # Errors
    ///
    /// Возвращает [`Failure::Status`], если сервер ответил с ошибкой, и
    /// [`Failure::Transport`] при сбое соединения или неверном адресе.
    fn fetch(&self, url: &str) -> impl Future<Output = Result<Vec<u8>, Failure>> + Send;
}

/// Источник по HTTP на крейте `reqwest`.
pub struct HttpFetcher {
    client: reqwest::Client,
}

impl HttpFetcher {
    /// Создаёт источник с клиентом по умолчанию.
    ///
    /// # Errors
    ///
    /// Возвращает [`Failure::Transport`], если клиент не удалось подготовить:
    /// например, не инициализировалось шифрование соединений.
    pub fn new() -> Result<Self, Failure> {
        let client = reqwest::Client::builder().build().map_err(transport)?;

        Ok(Self { client })
    }
}

impl Fetch for HttpFetcher {
    async fn fetch(&self, url: &str) -> Result<Vec<u8>, Failure> {
        let response = self.client.get(url).send().await.map_err(transport)?;
        let status = response.status();

        if !status.is_success() {
            return Err(Failure::Status(status.as_u16()));
        }

        let body = response.bytes().await.map_err(transport)?;

        Ok(body.to_vec())
    }
}

/// Превращает ошибку `reqwest` в сбой соединения с текстом причины.
fn transport(error: reqwest::Error) -> Failure {
    Failure::Transport(error.to_string())
}
