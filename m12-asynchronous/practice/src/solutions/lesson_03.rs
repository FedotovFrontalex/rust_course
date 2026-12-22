//! Эталонные решения задач урока 12.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Задача 1. Рантайм создаётся вручную; внутри — задачи с паузой.
pub fn ping_count(sites: Vec<String>) -> usize {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("рантайм создан");

    runtime.block_on(async {
        let handles: Vec<_> = sites
            .into_iter()
            .map(|_| tokio::spawn(async { tokio::time::sleep(Duration::from_millis(5)).await }))
            .collect();

        let asked = handles.len();

        for handle in handles {
            handle.await.expect("задача не паниковала");
        }

        asked
    })
}

/// Задача 2. Паника и отмена превращаются в `Err` с описанием.
pub async fn run_job(code: i32) -> Result<String, String> {
    let handle = tokio::spawn(async move {
        if code == 0 {
            panic!("код 0 недопустим");
        }

        tokio::time::sleep(Duration::from_millis(1)).await;
        format!("код {code} обработан")
    });

    if code < 0 {
        handle.abort();
    }

    match handle.await {
        Ok(text) => Ok(text),
        Err(error) if error.is_panic() => Err("задача паниковала".to_string()),
        Err(_) => Err("задача отменена".to_string()),
    }
}

/// Задача 3. Набор задач отдаёт результаты по мере готовности; порядок задаёт сортировка.
pub async fn double_all(values: Vec<u64>) -> Vec<u64> {
    let mut tasks = tokio::task::JoinSet::new();

    for value in values {
        tasks.spawn(async move {
            tokio::time::sleep(Duration::from_millis(value)).await;
            value * 2
        });
    }

    let mut doubled = Vec::with_capacity(tasks.len());

    while let Some(result) = tasks.join_next().await {
        doubled.push(result.expect("задача не паниковала"));
    }

    doubled.sort();

    doubled
}

/// Задача 4. Каждая часть считается в пуле блокирующих потоков.
pub async fn sum_of_squares(parts: Vec<u64>) -> u64 {
    let mut total = 0;

    for part in parts {
        let sum = tokio::task::spawn_blocking(move || {
            let mut sum = 0;

            for number in 1..=part {
                sum += number * number;
            }

            sum
        })
        .await
        .expect("поток не паниковал");

        total += sum;
    }

    total
}

/// Задача 5 со звёздочкой. Сервер и клиент в одной функции.
pub async fn echo_round_trip(message: &str) -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;

    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("клиент подключился");

        let mut buffer = [0; 1024];

        loop {
            let read = match socket.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(size) => size,
            };

            if socket.write_all(&buffer[..read]).await.is_err() {
                break;
            }
        }
    });

    let mut client = TcpStream::connect(address).await?;
    client.write_all(message.as_bytes()).await?;
    client.shutdown().await?;

    let mut echoed = String::new();
    client.read_to_string(&mut echoed).await?;

    Ok(echoed)
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
