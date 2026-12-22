//! Эталонные решения задач урока 12.7.
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_07`.

use std::future::{poll_fn, Future};
use std::marker::Unpin;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

/// Задача 1. Замыкание помнит счётчики между опросами.
pub fn poll_countdown(polls: u32) -> impl Future<Output = u32> {
    let mut left = polls;
    let mut spent = 0;

    poll_fn(move |context| {
        if left == 0 {
            Poll::Ready(spent)
        } else {
            left -= 1;
            spent += 1;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    })
}

/// Задача 2. Фьючерс в виде структуры с двумя счётчиками.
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

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.left == 0 {
            Poll::Ready(self.spent)
        } else {
            self.left -= 1;
            self.spent += 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// Задача 3. Общее состояние фьючерса и потока-таймера.
pub struct Shared {
    done: bool,
    waker: Option<Waker>,
}

/// Задача 3. Фьючерс-таймер.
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

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut shared = self.state.lock().expect("мьютекс не отравлен");

        if shared.done {
            Poll::Ready(())
        } else {
            shared.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Задача 4. Будильник, который будит поток исполнителя.
pub struct ThreadWaker {
    thread: thread::Thread,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.thread.unpark();
    }
}

/// Задача 4. Опрос, а на `Pending` — парковка потока до будильника.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWaker { thread: thread::current() }));
    let mut context = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

/// Задача 5 со звёздочкой. Два фьючерса под одной обёрткой; результат — кортеж.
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

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if this.first.is_none() {
            this.first = match Pin::new(&mut this.a).poll(cx) {
                Poll::Ready(value) => Some(value),
                Poll::Pending => None,
            };
        }

        if this.second.is_none() {
            this.second = match Pin::new(&mut this.b).poll(cx) {
                Poll::Ready(value) => Some(value),
                Poll::Pending => None,
            };
        }

        if this.first.is_some() && this.second.is_some() {
            Poll::Ready((
                this.first.take().expect("первый фьючерс готов"),
                this.second.take().expect("второй фьючерс готов"),
            ))
        } else {
            Poll::Pending
        }
    }
}

#[cfg(test)]
#[path = "../lesson_07_tests.rs"]
mod tests;
