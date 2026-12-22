//! Эталонные решения задач урока 21.5. «Браузерное API».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Цепочка DOM.
pub fn element_chain(id: &str) -> String {
    format!("window.document.get_element_by_id(\"{id}\")")
}

/// Задача 2. Событие по имени.
pub fn listener_event(event: &str) -> &'static str {
    match event {
        "click" => "нажатие мыши",
        "input" => "ввод текста",
        "submit" => "отправка формы",
        _ => "неизвестное событие",
    }
}

/// Задача 3. Время жизни замыкания.
pub fn closure_risk(mode: &str) -> &'static str {
    match mode {
        "own" => "гард владеет: JS-ссылка валидна, пока жив",
        "borrow" => "гард заимствует: не переживёт данные",
        "forget" => "владение отдано JS навсегда",
        "dropped" => "вызовы после Drop: closure invoked recursively or after being dropped",
        _ => "неизвестный режим",
    }
}

/// Задача 4. Чтение хранилища.
pub fn storage_get(key: &str) -> String {
    format!("localStorage.getItem(\"{key}\")")
}

/// Задача 5 со звёздочкой. Цепочка fetch.
pub fn fetch_steps(url: &str, steps: &[&str]) -> String {
    let mut chain = format!("fetch(\"{url}\")");
    for step in steps {
        chain.push_str(&format!(".then({step})"));
    }
    chain
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
