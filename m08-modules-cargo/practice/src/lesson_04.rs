//! Задачи урока 8.4. Зависимости.
//!
//! Проверка из папки `practice`: `cargo test lesson_04`.
//!
//! Версия в задачах — кортеж из трёх чисел: мажорная, минорная и патч.

/// Правда ли, что `actual` не ниже `required` (сравнение по всем трём числам).
#[allow(dead_code)]
fn at_least(actual: (u32, u32, u32), required: (u32, u32, u32)) -> bool {
    if actual.0 != required.0 {
        actual.0 > required.0
    } else if actual.1 != required.1 {
        actual.1 > required.1
    } else {
        actual.2 >= required.2
    }
}

/// Задача 1. Разбор строки «1.4.2» в три числа.
///
/// Пример: «1.4.2» даёт `Some((1, 4, 2))`, «1.4» и «1.4.кат» — `None`.
#[allow(unused_variables)]
pub fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    // TODO: решите задачу
    todo!()
}

/// Задача 2. Допускает ли требование `required` версию `actual`.
///
/// Пример: требование 1.4.2 допускает 1.9.0, но не 2.0.0;
/// требование 0.8 допускает 0.8.7, но не 0.9.0.
#[allow(unused_variables)]
pub fn allows(required: (u32, u32, u32), actual: (u32, u32, u32)) -> bool {
    // TODO: решите задачу
    todo!()
}

/// Задача 3. Вид обновления: «мажорная», «минорная», «патч» или «без изменений».
///
/// Пример: 1.4.2 -> 2.0.0 — мажорная, 1.4.2 -> 1.4.3 — патч.
#[allow(unused_variables)]
pub fn bump_kind(old: (u32, u32, u32), new: (u32, u32, u32)) -> &'static str {
    // TODO: решите задачу
    todo!()
}

/// Задача 4. Где используется зависимость из данного раздела `Cargo.toml`.
///
/// Пример: `[dev-dependencies]` — тесты и примеры.
#[allow(unused_variables)]
pub fn dependency_kind(section: &str) -> &'static str {
    // TODO: решите задачу
    todo!()
}

/// Задача 5 со звёздочкой. Сравнение требования из `Cargo.toml` с версией
/// из `Cargo.lock`: «подходит», «нужен cargo update» или «поменяйте требование».
///
/// Пример: требование 1.4.0 и замок 1.3.9 — нужен cargo update;
/// замок 2.0.0 — поменяйте требование.
#[allow(unused_variables)]
pub fn lock_status(required: (u32, u32, u32), locked: (u32, u32, u32)) -> &'static str {
    // TODO: решите задачу
    todo!()
}

#[cfg(all(test, not(feature = "solutions")))]
#[path = "lesson_04_tests.rs"]
mod tests;
