//! Задачи урока 11.1. Потоки.
//!
//! Проверка из папки `practice`: `cargo test lesson_01`.

/// Задача 1. Запускает замыкание в новом потоке, дожидается окончания
/// и возвращает результат замыкания.
#[allow(unused_variables)]
pub fn in_thread<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    // TODO: решите задачу 1
    todo!()
}

/// Задача 2. Запускает по потоку на каждую работу и возвращает результаты
/// в порядке переданных работ.
#[allow(unused_variables)]
pub fn run_all<T: Send + 'static>(jobs: Vec<Box<dyn FnOnce() -> T + Send>>) -> Vec<T> {
    // TODO: решите задачу 2
    todo!()
}

/// Задача 3. Для каждого текста считает слова в отдельном потоке;
/// результаты — в порядке текстов.
///
/// Пример: тексты `"два слова"`, `""`, `"три слова тут"` дают `[2, 0, 3]`.
#[allow(unused_variables)]
pub fn count_words(texts: Vec<String>) -> Vec<usize> {
    // TODO: решите задачу 3
    todo!()
}

/// Задача 4. Делит вектор пополам, каждую половину суммирует свой поток,
/// результаты складываются.
#[allow(unused_variables)]
pub fn sum_in_two_halves(numbers: Vec<u64>) -> u64 {
    // TODO: решите задачу 4
    todo!()
}

/// Задача 5 со звёздочкой. Применяет `transform` к каждому элементу
/// в отдельном потоке; результаты — в порядке элементов.
///
/// Пример: `parallel_map(vec![1, 2, 3], |n| n * 10)` даёт `[10, 20, 30]`.
#[allow(unused_variables)]
pub fn parallel_map<T, U, F>(items: Vec<T>, transform: F) -> Vec<U>
where
    T: Send + 'static,
    U: Send + 'static,
    F: Fn(T) -> U + Send + Sync + 'static,
{
    // TODO: решите задачу 5
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_01_tests.rs"]
mod tests;
