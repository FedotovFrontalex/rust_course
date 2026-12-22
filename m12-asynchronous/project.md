# Проект модуля 12. «Асинхронный сборщик данных по HTTP»

**Модуль:** 12. Асинхронность · **Проект**  
**Предыдущий урок:** [12.9. Надёжность](09-reliability.md) · **Дальше:** [Экзамен по модулю 12](exam.md)

## Постановка

Нужна утилита командной строки: скачать список адресов и сообщить по каждому результат — сколько байтов получено, какой код состояния вернул сервер, где истёк таймаут, а где соединение не удалось. Адресов десятки, и каждый отвечает по-своему: один — за сотые доли секунды, другой «висит» полминуты. По очереди программа стоит на самом медленном, а все сразу — заваливает сервер и сама страдает от таймаутов.

Сборщик держит несколько запросов одновременно, но не больше заданного числа, отводит своё время на каждый запрос, а по нажатию Ctrl+C останавливается аккуратно и печатает отчёт о том, что успел.

```text
collector
|-- src
|   |-- lib.rs        корень библиотеки: что видно снаружи
|   |-- fetch.rs      типаж источника `Fetch` и его реализация на `reqwest`
|   |-- report.rs     результат адреса, отчёт и его текст
|   |-- collect.rs    сборка: предел одновременных запросов, таймаут, отмена
|   `-- main.rs       программа командной строки
|-- tests
|   `-- collect.rs    тесты на подставном источнике, без сети
`-- Cargo.toml
```

Проект собирает приёмы всего модуля:

- `async`/`await`, задачи и `select!` (уроки 12.2–12.4);
- `Stream` и `buffer_unordered` как предел числа одновременных запросов (урок 12.6);
- асинхронный метод в типаже с обещанием `Send` (урок 12.8);
- токен отмены, Ctrl+C и трассировка (урок 12.9).

Главная идея проекта: **сеть за типажом.** Сборщик работает с любым источником, который умеет скачать адрес. Настоящий источник ходит по HTTP через крейт `reqwest`, подставной отвечает по сценарию — и вся логика проверяется тестами без сети и без ожидания.

## Что понадобится

- Крейт `reqwest` — HTTP-клиент для асинхронного Rust.
- Крейт `futures` — поток `buffer_unordered` (урок 12.6).
- Крейты `tokio` (функции `macros`, `rt-multi-thread`, `signal`, `time`) и `tokio-util` (функция `rt`).
- Крейты `tracing` и `tracing-subscriber` — события и их вывод в консоль (урок 12.9).

## Как работать

Проект — пошаговый разбор «делаем вместе». Создайте новый крейт командой `cargo new collector` и добавляйте файлы по этапам. После каждого этапа запускайте `cargo test`: тесты должны оставаться зелёными.

## Этап 1. Манифест

Зависимости делятся на две группы. Библиотеке нужны `reqwest`, `futures`, `tokio-util` и `tracing`; программе — `tokio` с рантаймом и обработкой сигналов и `tracing-subscriber` с возможностью `env-filter` — она включает `EnvFilter`, через который программа настраивает порог событий (урок 12.9). Функция `test-util` у `tokio` нужна только тестам: она останавливает время (урок 12.9), поэтому записана в `[dev-dependencies]`. Таблица линтов требует у открытых функций разделы `# Errors` и `# Panics` (урок 10.6).

**Файл `Cargo.toml`**

```toml
[package]
name = "collector"
version = "0.1.0"
edition = "2024"

[dependencies]
futures = "0.3"
reqwest = "0.13"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "signal", "time"] }
tokio-util = { version = "0.7", features = ["rt"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

[dev-dependencies]
tokio = { version = "1", features = ["test-util"] }

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

## Этап 2. Источник данных

Сборке не важно, откуда приходят байты. Источник описан типажом: «скачай адрес и верни тело или причину отказа». Метод объявлен с обещанием `Send` (урок 12.8) — фьючерсы запросов работают внутри задачи, запущенной через `tokio::spawn`.

**Файл `src/fetch.rs`**

```rust,ignore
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
```

Разберите по строкам:

- **Типаж.** `fn fetch(&self, url: &str) -> impl Future<Output = Result<Vec<u8>, Failure>> + Send` — вторая форма из урока 12.8: обобщённый код может передать фьючерс в задачу.
- **Реализация.** Метод написан как обычная `async fn`: такая запись подходит под объявление с `impl Future`. Три шага — отправить запрос, проверить код состояния, прочитать тело; ошибка любого шага становится `Failure::Transport` с текстом причины.
- **Конструктор.** `reqwest::Client::new()` паникует, если не инициализировалось шифрование. Проект вызывает `Client::builder().build()`, которое возвращает `Result`, и превращает ошибку в ту же `Failure::Transport`: в библиотеке паник нет.
- **Клиент один.** `HttpFetcher` хранит клиент и переиспользует его: `reqwest` держит пул соединений, и повторные запросы к одному серверу идут быстрее.

## Этап 3. Отчёт

Отчёт не зависит от сети: это данные о том, чем закончился каждый адрес. Текст отчёта собирает одна функция — её удобно проверить тестом.

**Файл `src/report.rs`**

```rust,ignore
//! Отчёт: результат каждого адреса и итог сборки.

use std::time::Duration;

use crate::fetch::Failure;

/// Результат одного адреса.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Тело скачано; поле — число байтов.
    Downloaded { bytes: usize },
    /// Источник сообщил об ошибке.
    Failed(Failure),
    /// Время на запрос истекло.
    TimedOut,
    /// Запрос остановлен сигналом отмены.
    Cancelled,
}

/// Одна строка отчёта: адрес, результат и затраченное время.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Адрес, который скачивали.
    pub url: String,
    /// Чем закончился запрос.
    pub outcome: Outcome,
    /// Сколько времени занял запрос — или ожидание сигнала.
    pub elapsed: Duration,
}

/// Отчёт о сборке: строки в порядке адресов и общее время.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Результаты в том же порядке, что и адреса на входе.
    pub lines: Vec<Line>,
    /// Время всей сборки.
    pub elapsed: Duration,
}

impl Report {
    /// Число скачанных адресов.
    pub fn downloaded(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| matches!(line.outcome, Outcome::Downloaded { .. }))
            .count()
    }

    /// Суммарное число скачанных байтов.
    pub fn total_bytes(&self) -> usize {
        let mut total = 0;

        for line in &self.lines {
            if let Outcome::Downloaded { bytes } = &line.outcome {
                total += bytes;
            }
        }

        total
    }

    /// Число адресов, остановленных сигналом.
    pub fn cancelled(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.outcome == Outcome::Cancelled)
            .count()
    }

    /// Готовый текст отчёта: по строке на адрес и итоговая строка.
    pub fn render(&self) -> String {
        let width = self.width();
        let mut text: Vec<String> = self.lines.iter().map(|line| line.text(width)).collect();

        text.push(format!(
            "скачано {} из {}, {} байт, отменено {}, время {:.2} с",
            self.downloaded(),
            self.lines.len(),
            self.total_bytes(),
            self.cancelled(),
            self.elapsed.as_secs_f64(),
        ));

        text.join("\n")
    }

    /// Ширина колонки адресов — по самому длинному адресу.
    fn width(&self) -> usize {
        self.lines
            .iter()
            .map(|line| line.url.len())
            .max()
            .unwrap_or(0)
    }
}

impl Line {
    /// Строка отчёта: адрес, дополненный пробелами до `width`, результат и время.
    fn text(&self, width: usize) -> String {
        let verdict = match &self.outcome {
            Outcome::Downloaded { bytes } => format!("ок, {bytes} байт"),
            Outcome::Failed(Failure::Status(code)) => format!("код состояния {code}"),
            Outcome::Failed(Failure::Transport(message)) => format!("сбой: {message}"),
            Outcome::TimedOut => "таймаут".to_string(),
            Outcome::Cancelled => "отменено".to_string(),
        };

        format!(
            "{:<width$}  {:<18}  {:.2} с",
            self.url,
            verdict,
            self.elapsed.as_secs_f64()
        )
    }
}
```

Разберите по строкам:

- **`Outcome`.** Четыре исхода: скачано (с числом байтов), источник сообщил об ошибке, время истекло, запрос остановлен сигналом. Источник не знает ни о таймауте, ни об отмене — их добавляет сборка.
- **Порядок.** `Report.lines` идёт в том же порядке, что и адреса на входе, каким бы ни был порядок завершения запросов.
- **Текст.** `render` подбирает ширину колонки адресов по самому длинному адресу и добавляет итоговую строку.

## Этап 4. Сборка

Главная функция проекта: запускает запросы с пределом, ставит таймаут на каждый и слушает сигнал отмены.

**Файл `src/collect.rs`**

```rust,ignore
//! Сборка: запускает запросы с пределом числа одновременных, ставит таймаут
//! на каждый и останавливает работу по сигналу.

use std::time::Duration;

use futures::stream::{self, StreamExt};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::fetch::Fetch;
use crate::report::{Line, Outcome, Report};

/// Скачивает все адреса и составляет отчёт.
///
/// Одновременно выполняется не больше `limit` запросов; на каждый отведено
/// `timeout`. После отмены `token` невыполненные адреса получают результат
/// [`Outcome::Cancelled`], а текущие запросы останавливаются.
///
/// # Panics
///
/// Паникует, если `limit` равно нулю.
pub async fn collect<F: Fetch>(
    fetcher: &F, urls: &[String], limit: usize, timeout: Duration, token: CancellationToken,
) -> Report {
    assert!(limit > 0, "предел одновременных запросов должен быть положительным");

    let start = Instant::now();
    let requests = urls
        .iter()
        .map(|url| fetch_one(fetcher, url, timeout, &token));
    let outcomes = stream::iter(requests)
        .buffer_unordered(limit)
        .collect::<Vec<_>>()
        .await;
    let lines = urls
        .iter()
        .cloned()
        .zip(outcomes)
        .map(|(url, (outcome, elapsed))| Line {
            url,
            outcome,
            elapsed,
        })
        .collect();

    Report {
        lines,
        elapsed: start.elapsed(),
    }
}

/// Скачивает один адрес с таймаутом и остановкой по сигналу.
#[tracing::instrument(skip(fetcher, token))]
async fn fetch_one<F: Fetch>(
    fetcher: &F, url: &str, timeout: Duration, token: &CancellationToken,
) -> (Outcome, Duration) {
    let start = Instant::now();

    if token.is_cancelled() {
        tracing::info!("пропущен: сигнал отмены уже получен");
        return (Outcome::Cancelled, start.elapsed());
    }

    let download = tokio::time::timeout(timeout, fetcher.fetch(url));
    let outcome = tokio::select! {
        _ = token.cancelled() => Outcome::Cancelled,
        result = download => match result {
            Ok(Ok(body)) => Outcome::Downloaded { bytes: body.len() },
            Ok(Err(failure)) => Outcome::Failed(failure),
            Err(_elapsed) => Outcome::TimedOut,
        },
    };

    tracing::info!(?outcome, "готово");
    (outcome, start.elapsed())
}
```

Разберите по строкам:

- **Предел одновременных.** Поток `stream::iter(requests)` отдаёт фьючерсы запросов, а `buffer_unordered(limit)` держит открытыми не больше `limit` штук (урок 12.6). Результаты выдаются в порядке входа, поэтому адрес и результат сводятся парой `zip`.
- **Таймаут.** `tokio::time::timeout(timeout, fetcher.fetch(url))` (урок 12.4). Истёкшее время даёт `Outcome::TimedOut`.
- **Отмена.** `select!` ждёт сразу загрузку и `token.cancelled()`. Отмена прерывает загрузку на середине — для ответа по HTTP это допустимо: недокачанный ответ просто не попадёт в отчёт (урок 12.9).
- **Экономия.** Если сигнал уже пришёл, новый запрос не начинается: `is_cancelled()` в начале `fetch_one` сразу возвращает `Outcome::Cancelled`.
- **Трассировка.** Атрибут `#[tracing::instrument]` создаёт промежуток `fetch_one` с полем `url`, а события `info!` отмечают пропуск и готовность. В консоль они попадут, только если поднять порог — об этом этап 5.

## Этап 5. Корень библиотеки и программа

**Файл `src/lib.rs`**

```rust,ignore
//! Сборщик данных по HTTP: скачивает адреса одновременно, с пределом числа
//! одновременных запросов, таймаутом на запрос и отменой по сигналу.
//!
//! Сеть спрятана за типажом [`Fetch`], поэтому сборка проверяется на подставном
//! источнике без сети — так делают тесты этого крейта.

pub mod collect;
pub mod fetch;
pub mod report;

pub use collect::collect;
pub use fetch::{Failure, Fetch, HttpFetcher};
pub use report::{Line, Outcome, Report};
```

Программа разбирает аргументы, готовит источник и ждёт либо окончания сборки, либо Ctrl+C.

**Файл `src/main.rs`**

```rust,ignore
//! Программа командной строки: собирает адреса из аргументов и печатает отчёт.
//!
//! Запуск: `cargo run -- <предел> <таймаут в секундах> <адрес>...`

use std::env;
use std::process::ExitCode;
use std::time::Duration;

use collector::{collect, HttpFetcher};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some([limit, seconds, addresses @ ..]) = arguments.as_slice() else {
        return usage();
    };

    let (Ok(limit), Ok(seconds)) = (limit.parse::<usize>(), seconds.parse::<u64>()) else {
        eprintln!("предел и таймаут должны быть целыми числами");
        return ExitCode::from(2);
    };

    if addresses.is_empty() {
        return usage();
    }

    let fetcher = match HttpFetcher::new() {
        Ok(fetcher) => fetcher,
        Err(failure) => {
            eprintln!("не удалось подготовить HTTP-клиент: {failure:?}");
            return ExitCode::from(1);
        }
    };

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let token = CancellationToken::new();
    let worker_token = token.clone();
    let addresses: Vec<String> = addresses.to_vec();
    let timeout = Duration::from_secs(seconds);
    let collecting = tokio::spawn(async move {
        collect(&fetcher, &addresses, limit, timeout, worker_token).await
    });

    let report = tokio::select! {
        report = &mut collecting => match report {
            Ok(report) => report,
            Err(error) => {
                eprintln!("сборка прервана: {error}");
                return ExitCode::from(1);
            }
        },
        _ = tokio::signal::ctrl_c() => {
            tracing::warn!("получен Ctrl+C: текущие запросы останавливаются");
            token.cancel();
            collecting.await.expect("сборка не паниковала")
        }
    };

    println!("{}", report.render());
    ExitCode::SUCCESS
}

/// Печатает подсказку и возвращает код ошибки аргументов.
fn usage() -> ExitCode {
    eprintln!("использование: collector <предел> <таймаут в секундах> <адрес>...");
    ExitCode::from(2)
}
```

Разберите по строкам:

- **Аргументы.** `collector <предел> <таймаут в секундах> <адрес>...` — всё разбирается вручную, как в Модуле 11; крейт для командных интерфейсов появится в Модуле 15. Ошибка в аргументах — подсказка и код 2.
- **Подписчик.** Порог событий берётся из `RUST_LOG`, а без него остаётся `warn`: в консоли видны предупреждения и сам отчёт. Запустите с `RUST_LOG=collector=info` — появятся строки о каждом адресе.
- **Две задачи.** Сборка запущена через `tokio::spawn` и живёт в отдельной задаче; `main` ждёт её дескриптор или сигнал — что случится раньше. Дескриптор в ветви `select!` взят по изменяемой ссылке, чтобы после ветви его можно было ждать ещё раз.
- **Ctrl+C.** Сигнал не убивает процесс. `token.cancel()` останавливает текущие запросы, `collecting.await` дожидается задачи, и программа печатает отчёт с отметками «отменено».

## Этап 6. Тесты без сети

Сеть в тестах медленная и непредсказуемая, поэтому источник подставной: ответ задаётся именем адреса, а время остановлено — таймаут длиной в минуту и пауза в 20 мс длятся одинаково, мгновенно.

**Файл `tests/collect.rs`**

```rust,ignore
//! Интеграционные тесты библиотеки `collector`: сборка на подставном источнике.
//!
//! Время в тестах остановлено, поэтому таймауты и паузы длятся мгновенно.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use collector::{collect, Failure, Fetch, Outcome, Report};
use tokio_util::sync::CancellationToken;

/// Подставной источник. Имя адреса задаёт ответ: `slow` — дольше таймаута,
/// `mid` — вдвое дольше обычного, `missing` — код 404, `broken` — сбой соединения.
#[derive(Default)]
struct Scripted {
    calls: Arc<AtomicUsize>,
    in_flight: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}

impl Fetch for Scripted {
    async fn fetch(&self, url: &str) -> Result<Vec<u8>, Failure> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let active = self.in_flight.fetch_add(1, Ordering::Relaxed) + 1;
        self.peak.fetch_max(active, Ordering::Relaxed);

        tokio::time::sleep(delay(url)).await;

        self.in_flight.fetch_sub(1, Ordering::Relaxed);

        if url.contains("missing") {
            return Err(Failure::Status(404));
        }
        if url.contains("broken") {
            return Err(Failure::Transport("нет соединения".to_string()));
        }

        Ok(vec![b'x'; url.len()])
    }
}

/// Пауза источника по имени адреса.
fn delay(url: &str) -> Duration {
    if url.contains("slow") {
        Duration::from_secs(60)
    } else if url.contains("mid") {
        Duration::from_millis(20)
    } else {
        Duration::from_millis(10)
    }
}

/// Адреса по именам.
fn urls(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| format!("https://{name}")).collect()
}

/// Таймаут, которого хватает обычному адресу и не хватает адресу `slow`.
fn timeout() -> Duration {
    Duration::from_millis(100)
}

/// Результаты в порядке адресов.
fn outcomes(report: &Report) -> Vec<&Outcome> {
    report.lines.iter().map(|line| &line.outcome).collect()
}

/// Запускает отмену через `pause` (виртуального времени).
fn cancel_after(pause: Duration, token: &CancellationToken) {
    let canceller = token.clone();

    tokio::spawn(async move {
        tokio::time::sleep(pause).await;
        canceller.cancel();
    });
}

#[tokio::test(start_paused = true)]
async fn results_keep_the_order_of_addresses() {
    let source = Scripted::default();
    let addresses = urls(&["mid/first", "fast/second", "fast/third"]);

    let report = collect(&source, &addresses, 3, timeout(), CancellationToken::new()).await;

    for line in &report.lines {
        assert!(
            matches!(line.outcome, Outcome::Downloaded { .. }),
            "{line:?}"
        );
    }
    assert_eq!(report.lines[0].url, "https://mid/first");
    assert_eq!(report.lines[1].url, "https://fast/second");
    let sizes: Vec<usize> = addresses.iter().map(|url| url.len()).collect();
    assert_eq!(report.total_bytes(), sizes.iter().sum::<usize>());
}

#[tokio::test(start_paused = true)]
async fn every_kind_of_failure_has_its_result() {
    let source = Scripted::default();
    let addresses = urls(&["missing/a", "broken/b", "slow/c"]);

    let report = collect(&source, &addresses, 3, timeout(), CancellationToken::new()).await;

    assert_eq!(
        outcomes(&report),
        [
            &Outcome::Failed(Failure::Status(404)),
            &Outcome::Failed(Failure::Transport("нет соединения".to_string())),
            &Outcome::TimedOut,
        ]
    );
    assert_eq!(report.downloaded(), 0);
    assert_eq!(report.total_bytes(), 0);
}

#[tokio::test(start_paused = true)]
async fn no_more_requests_than_the_limit_run_together() {
    let source = Scripted::default();
    let addresses = urls(&["a", "b", "c", "d", "e", "f"]);

    let report = collect(&source, &addresses, 2, timeout(), CancellationToken::new()).await;

    assert_eq!(source.peak.load(Ordering::Relaxed), 2);
    assert_eq!(source.calls.load(Ordering::Relaxed), 6);
    assert_eq!(report.downloaded(), 6);
}

#[tokio::test(start_paused = true)]
async fn cancellation_keeps_finished_results_and_skips_the_rest() {
    let source = Scripted::default();
    let addresses = urls(&["mid/a", "mid/b", "mid/c", "mid/d"]);
    let token = CancellationToken::new();
    cancel_after(Duration::from_millis(30), &token);

    let report = collect(&source, &addresses, 2, timeout(), token).await;

    assert_eq!(report.downloaded(), 2);
    assert_eq!(report.cancelled(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_request_in_flight_stops_at_the_signal() {
    let source = Scripted::default();
    let addresses = urls(&["slow/a", "fast/b"]);
    let token = CancellationToken::new();
    cancel_after(Duration::from_millis(30), &token);

    let report = collect(&source, &addresses, 1, Duration::from_secs(10), token).await;

    let found = outcomes(&report);
    assert_eq!(found, [&Outcome::Cancelled, &Outcome::Cancelled]);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_token_sends_no_requests() {
    let source = Scripted::default();
    let token = CancellationToken::new();
    token.cancel();

    let report = collect(&source, &urls(&["a", "b"]), 2, timeout(), token).await;

    assert_eq!(source.calls.load(Ordering::Relaxed), 0);
    assert_eq!(report.cancelled(), 2);
}

#[tokio::test(start_paused = true)]
async fn report_text_lists_every_address_and_the_total() {
    let source = Scripted::default();
    let addresses = urls(&["ok/a", "missing/b"]);

    let report = collect(&source, &addresses, 2, timeout(), CancellationToken::new()).await;
    let mut lines = report.render().lines();

    let first = lines.next().expect("первая строка есть");
    assert!(first.starts_with("https://ok/a"), "получилось: {first}");
    assert!(first.contains(&format!("ок, {} байт", "https://ok/a".len())));
    assert!(lines.next().unwrap().contains("код состояния 404"));
    let total = lines.next().expect("итоговая строка есть");
    let expected = format!("скачано 1 из 2, {} байт, отменено 0,", "https://ok/a".len());
    assert!(total.starts_with(&expected), "получилось: {total}");
    assert_eq!(lines.next(), None);
}

#[tokio::test]
#[should_panic(expected = "положительным")]
async fn zero_limit_is_a_bug() {
    let source = Scripted::default();
    let token = CancellationToken::new();

    collect(&source, &urls(&["a"]), 0, timeout(), token).await;
}
```

- `results_keep_the_order_of_addresses` — медленный адрес стоит первым, но строки отчёта идут в порядке входа;
- `every_kind_of_failure_has_its_result` — код состояния, сбой соединения и таймаут различаются;
- `no_more_requests_than_the_limit_run_together` — при пределе 2 в каждый момент работает не больше двух запросов, а всего выполнено шесть;
- `cancellation_keeps_finished_results_and_skips_the_rest` — сигнал останавливает ещё не начатые запросы, готовые результаты остаются;
- `a_request_in_flight_stops_at_the_signal` — запрос, идущий дольше таймаута, останавливается сигналом;
- `a_cancelled_token_sends_no_requests` — после сигнала источник не получает ни одного вызова;
- `report_text_lists_every_address_and_the_total` — текст отчёта содержит строку на адрес и итог;
- `zero_limit_is_a_bug` — нулевой предел запросов означает ошибку программиста, а не режим работы.

Подставной источник считает запросы тремя атомарными счётчиками (урок 11.5): всего вызовов, выполняющихся сейчас и максимум одновременно. Время в проекте — `tokio::time::Instant`, поэтому в тестах оно тоже виртуальное.

## Этап 7. Прогон

Запустите рядом с проектом простой веб-сервер: он отдаёт файлы текущей папки. В PowerShell из папки `collector`:

```console
$ python -m http.server 8080
```

В другом окне, из той же папки:

```console
$ cargo run -- 4 2 http://127.0.0.1:8080/Cargo.toml http://127.0.0.1:8080/README.md http://127.0.0.1:8080/missing.txt
```

Вывод близок к такому (время зависит от машины, число байтов — от размера вашего `Cargo.toml`):

```text
http://127.0.0.1:8080/Cargo.toml   ок, 438 байт        0.01 с
http://127.0.0.1:8080/README.md    код состояния 404   0.01 с
http://127.0.0.1:8080/missing.txt  код состояния 404   0.01 с
скачано 1 из 3, 438 байт, отменено 0, время 0.02 с
```

Файлов `README.md` и `missing.txt` в папке нет — сервер отвечает кодом 404, и сборщик показывает его в отчёте.

Теперь отмена. Возьмите адреса, которые долго не отвечают, и таймаут в 30 секунд:

```console
$ cargo run -- 4 30 http://10.255.255.1/a http://10.255.255.1/b http://10.255.255.1/c
```

Через пару секунд нажмите Ctrl+C. Программа не исчезнет, а напечатает отчёт:

```text
http://10.255.255.1/a  отменено            2.05 с
http://10.255.255.1/b  отменено            2.05 с
http://10.255.255.1/c  отменено            2.05 с
скачано 0 из 3, 0 байт, отменено 3, время 2.05 с
```

Наконец, поднимите порог событий и повторите первый запуск. В PowerShell перед командой задайте переменную: `$env:RUST_LOG = "collector=info"`.

```console
$ cargo run -- 2 2 http://127.0.0.1:8080/Cargo.toml http://127.0.0.1:8080/README.md
```

С событиями уровня `info` видны промежуток `fetch_one` и его поле `url` — строки разных запросов не путаются (урок 12.9).

## Финальная проверка

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
$ cargo run -- 4 2 http://127.0.0.1:8080/Cargo.toml
```

Проект засчитан, если первые три команды молчат или заканчиваются строками `test result: ok`, а последняя печатает отчёт. Проверьте руками:

- предел: запустите с пределом 1 и с пределом 8 на десяти адресах локального сервера — отчёты одинаковы, а время меньше у большего предела;
- таймаут: адрес `http://10.255.255.1/a` с таймаутом в одну секунду даёт строку «таймаут» примерно через секунду;
- отмена: Ctrl+C во время долгой сборки приводит к отчёту, а не к молчаливому исчезновению программы;
- события: `RUST_LOG=collector=info` добавляет строки трассировки, без переменной их нет;
- аргументы: без аргументов программа печатает подсказку и возвращает код 2; с нечисловым пределом — сообщение и код 2. Код возвращает `$LASTEXITCODE` в PowerShell.

## Справочная реализация

Готовый проект — в папке `project/`: библиотека из трёх модулей, программа командной строки и восемь интеграционных тестов. Все тесты идут с остановленным временем и не выходят в сеть.

## Документация

Документация Rust написана на английском. У книги «The Rust Programming Language» есть русский перевод — ссылка на него стоит в скобках после главы.

| О чём | Где почитать |
|---|---|
| HTTP-клиент | [`reqwest`](https://docs.rs/reqwest/latest/reqwest/) · [`Client`](https://docs.rs/reqwest/latest/reqwest/struct.Client.html) · [`ClientBuilder`](https://docs.rs/reqwest/latest/reqwest/struct.ClientBuilder.html) · [`Response`](https://docs.rs/reqwest/latest/reqwest/struct.Response.html) |
| Асинхронный метод в типаже | [Книга «Asynchronous Programming in Rust», «Async in Traits»](https://rust-lang.github.io/async-book/07_workarounds/05_async_in_traits.html) · [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html) |
| Поток с пределом | [`StreamExt`](https://docs.rs/futures/latest/futures/stream/trait.StreamExt.html) · [`stream::iter`](https://docs.rs/futures/latest/futures/stream/fn.iter.html) · [`BufferUnordered`](https://docs.rs/futures/latest/futures/stream/struct.BufferUnordered.html) |
| Таймаут и выбор | [`timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) · [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) · [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html) |
| Отмена и сигналы | [`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) · [`ctrl_c`](https://docs.rs/tokio/latest/tokio/signal/fn.ctrl_c.html) · [Tokio: Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown) |
| Трассировка | [`#[instrument]`](https://docs.rs/tracing/latest/tracing/attr.instrument.html) · [`EnvFilter`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html) |
| Тесты с остановленным временем | [`#[tokio::test]`](https://docs.rs/tokio/latest/tokio/attr.test.html) · [Tokio: Unit Testing](https://tokio.rs/tokio/topics/testing) |
| Аргументы и код выхода | [`env::args`](https://doc.rust-lang.org/std/env/fn.args.html) · [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) |

## Задания для самостоятельного расширения

1. **Повторы.** Адрес, закончившийся сбоем соединения, повторяйте до трёх раз с паузой между попытками. Подсказка: оберните вызов `fetch` в цикл и возвращайте `Failure::Transport` только после последней попытки — сравните с задачей 5 урока 12.2.
2. **Ограничение скорости.** Не начинайте больше `n` запросов в секунду. Подсказка: ждите такт `tokio::time::interval` перед каждым новым запросом (урок 12.4).
3. **Прогресс.** Отправляйте результаты в канал `mpsc`, а отдельная задача печатает их по мере поступления. Подсказка: порядок строк тогда зависит от скорости ответов — сравните его с порядком в отчёте (уроки 12.5 и 12.6).
4. **Семафор.** Замените `buffer_unordered` на задачи `tokio::spawn` с `Semaphore` как пределом одновременных запросов (урок 12.5) и соберите результаты через `JoinSet` (урок 12.3). Сравните две версии: что пришлось добавить?
5. **События в файл.** Направьте события трассировки в файл. Подсказка: у подписчика `fmt` есть метод `with_writer`, которому передают место записи.
