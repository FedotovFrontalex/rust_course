//! Задачи урока 12.7. Под капотом.
//!
//! Проверка из папки `practice`: `cargo test lesson_07`.

use std::future::Future;
use std::marker::Unpin;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

/// Задача 1. Фьючерс из `poll_fn`: `polls` раз отвечает `Pending` и отдаёт их число.
#[allow(unused_variables)]
pub fn poll_countdown(polls: u32) -> impl Future<Output = u32> {
    // TODO: решите задачу 1
    async move { todo!("решите задачу") }
}

/// Фьючерс, который отвечает `Pending` заданное число раз (задача 2).
#[allow(dead_code)]
pub struct Countdown {
    left: u32,
    spent: u32,
}

impl Countdown {
    /// Создаёт фьючерс, который ответит `Pending` `polls` раз.
    pub fn new(polls: u32) -> Self {
        Self { left: polls, spent: 0 }
    }
}

impl Future for Countdown {
    type Output = u32;

    #[allow(unused_variables, unused_mut)]
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // TODO: решите задачу 2
        todo!()
    }
}

/// Общее состояние фьючерса `Delay` и потока-таймера (задача 3).
#[allow(dead_code)]
pub struct Shared {
    done: bool,
    waker: Option<Waker>,
}

/// Фьючерс-таймер: завершается, когда поток-таймер выставит `done` (задача 3).
#[allow(dead_code)]
pub struct Delay {
    state: Arc<Mutex<Shared>>,
}

impl Delay {
    /// Запускает поток, который через `millis` миллисекунд выставит `done` и разбудит фьючерс.
    pub fn from_millis(millis: u64) -> Self {
        let state = Arc::new(Mutex::new(Shared { done: false, waker: None }));
        let timer = Arc::clone(&state);

        thread::spawn(move || {
            thread::sleep(Duration::from_millis(millis));

            let mut shared = timer.lock().expect("мьютекс не отравлен");
            shared.done = true;

            if let Some(waker) = shared.waker.take() {
                waker.wake();
            }
        });

        Self { state }
    }
}

impl Future for Delay {
    type Output = ();

    #[allow(unused_variables)]
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // TODO: решите задачу 3
        todo!()
    }
}

/// Будильник, который будит поток исполнителя через `unpark` (задача 4).
pub struct ThreadWaker {
    thread: thread::Thread,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.thread.unpark();
    }
}

/// Задача 4. Простейший исполнитель: опрашивает фьючерс, а на `Pending` паркует поток.
#[allow(unused_variables)]
pub fn block_on<F: Future>(future: F) -> F::Output {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Два фьючерса под одной обёрткой; результат — кортеж.
#[allow(dead_code)]
pub struct Both<A, B>
where
    A: Future,
    B: Future,
{
    a: A,
    b: B,
    first: Option<A::Output>,
    second: Option<B::Output>,
}

// Результаты — обычные значения, и им закрепление не нужно: обёртка `Unpin`,
// если `Unpin` оба фьючерса.
impl<A: Future + Unpin, B: Future + Unpin> Unpin for Both<A, B> {}

impl<A, B> Both<A, B>
where
    A: Future,
    B: Future,
{
    /// Объединяет два фьючерса.
    pub fn new(a: A, b: B) -> Self {
        Self { a, b, first: None, second: None }
    }
}

impl<A, B> Future for Both<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
{
    type Output = (A::Output, B::Output);

    #[allow(unused_variables, unused_mut)]
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // TODO: решите задачу 5
        todo!()
    }
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_07_tests.rs"]
mod tests;
