//! Тесты к задачам урока 21.5. «Браузерное API».

use super::*;

#[test]
fn element_chain_builds_path() {
    assert_eq!(
        element_chain("title"),
        "window.document.get_element_by_id(\"title\")"
    );
}

#[test]
fn listener_event_names_events() {
    assert_eq!(listener_event("click"), "нажатие мыши");
    assert_eq!(listener_event("input"), "ввод текста");
    assert_eq!(listener_event("submit"), "отправка формы");
    assert_eq!(listener_event("hover"), "неизвестное событие");
}

#[test]
fn closure_risk_describes_lifetimes() {
    assert_eq!(
        closure_risk("dropped"),
        "вызовы после Drop: closure invoked recursively or after being dropped"
    );
    assert_eq!(closure_risk("magic"), "неизвестный режим");
}

#[test]
fn storage_get_builds_path() {
    assert_eq!(
        storage_get("последний"),
        "localStorage.getItem(\"последний\")"
    );
}

#[test]
fn fetch_steps_chains_then() {
    let steps = ["json", "render"];
    assert_eq!(
        fetch_steps("api.ru", &steps),
        "fetch(\"api.ru\").then(json).then(render)"
    );
    assert_eq!(fetch_steps("api.ru", &[]), "fetch(\"api.ru\")");
}
