//! Эталонные решения задач урока 11.3.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_03`.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

/// Задача 1. Отправитель уничтожается вместе с потоком — канал закрывается сам.
pub fn countdown(from: u64) -> Vec<u64> {
    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        for number in (1..=from).rev() {
            sender.send(number).unwrap();
        }
    });

    receiver.iter().collect()
}

/// Задача 2. Два канала: числа идут в поток, квадраты возвращаются.
pub fn squares_via_thread(numbers: Vec<u64>) -> Vec<u64> {
    let (requests, incoming) = mpsc::channel();
    let (replies, results) = mpsc::channel();
    let count = numbers.len();

    thread::spawn(move || {
        for number in incoming.iter() {
            replies.send(number * number).unwrap();
        }
    });

    for number in numbers {
        requests.send(number).unwrap();
    }
    drop(requests);

    results.iter().take(count).collect()
}

/// Задача 3. Клон отправителя на поток; суммы приходят в одном канале.
pub fn total_from_parts(parts: Vec<Vec<u64>>) -> u64 {
    let (sender, receiver) = mpsc::channel();

    let handles: Vec<_> = parts
        .into_iter()
        .map(|part| {
            let sender = sender.clone();
            thread::spawn(move || sender.send(part.iter().sum::<u64>()).unwrap())
        })
        .collect();

    drop(sender);
    let total: u64 = receiver.iter().sum();

    for handle in handles {
        handle.join().unwrap();
    }
    total
}

/// Задача 4. Неблокирующий приём до опустошения очереди.
///
/// То же самое короче: `receiver.try_iter().last()`.
pub fn latest<T>(receiver: &mpsc::Receiver<T>) -> Option<T> {
    let mut last = None;
    while let Ok(value) = receiver.try_recv() {
        last = Some(value);
    }
    last
}

/// Задача 5 со звёздочкой. Работники с общей очередью и ответным каналом.
pub fn run_with_pool(size: usize, jobs: Vec<Box<dyn FnOnce() -> u64 + Send>>) -> Vec<u64> {
    type Job = Box<dyn FnOnce() -> u64 + Send>;
    type Request = (usize, Job, mpsc::Sender<(usize, u64)>);

    let (requests, incoming) = mpsc::channel::<Request>();
    let incoming = Arc::new(Mutex::new(incoming));
    let (replies, results) = mpsc::channel();

    let workers: Vec<_> = (0..size.max(1))
        .map(|_| {
            let incoming = Arc::clone(&incoming);
            thread::spawn(move || loop {
                let request = incoming.lock().unwrap().recv();
                match request {
                    Ok((index, job, reply_to)) => reply_to.send((index, job())).unwrap(),
                    Err(_) => break,
                }
            })
        })
        .collect();

    let count = jobs.len();
    for (index, job) in jobs.into_iter().enumerate() {
        requests.send((index, job, replies.clone())).unwrap();
    }
    drop(requests);

    let mut values: Vec<Option<u64>> = vec![None; count];
    for _ in 0..count {
        let (index, value) = results.recv().unwrap();
        values[index] = Some(value);
    }

    for worker in workers {
        worker.join().unwrap();
    }

    values.into_iter().map(|value| value.expect("результат получен")).collect()
}

#[cfg(test)]
#[path = "../lesson_03_tests.rs"]
mod tests;
