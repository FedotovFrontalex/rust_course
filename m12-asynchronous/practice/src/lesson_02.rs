//! Задачи урока 12.2. `async`/`await`.
//!
//! Проверка из папки `practice`: `cargo test lesson_02`.

use std::future::Future;
use std::time::Duration;

/// Задача 1. Ждёт `delay` асинхронной паузой и возвращает удвоенное `value`.
#[allow(unused_variables)]
pub async fn double_after(value: u64, delay: Duration) -> u64 {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Дожидается обоих фьючерсов одновременно и возвращает пару их результатов.
#[allow(unused_variables)]
pub async fn together<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Изображает запрос очков: пауза 2 мс, затем `Ok` — по 10 очков за букву имени.
/// Имени `ghost` соответствует `Err` с сообщением, в котором есть это имя.
#[allow(unused_variables)]
pub async fn fetch_score(name: &str) -> Result<u32, String> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Запрашивает очки для каждого имени по очереди и складывает.
/// Неудачный запрос делает неудачным весь результат.
#[allow(unused_variables)]
pub async fn total_score(names: &[&str]) -> Result<u32, String> {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. До `attempts` раз вызывает `operation`, передавая номер
/// попытки (с единицы). `Some` — успех; `None` — пауза `pause` и новая попытка.
/// Когда попытки исчерпаны, возвращает `None`.
#[allow(unused_variables, unused_mut)]
pub async fn retry_until<T, F, Fut>(mut operation: F, attempts: u32, pause: Duration) -> Option<T>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Option<T>>,
{
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_02_tests.rs"]
mod tests;
