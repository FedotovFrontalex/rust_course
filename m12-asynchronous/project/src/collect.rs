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
