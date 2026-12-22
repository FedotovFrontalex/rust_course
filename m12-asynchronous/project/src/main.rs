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
