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
