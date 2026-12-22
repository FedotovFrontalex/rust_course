//! Тесты к задачам урока 22.7. «Память».

use super::*;

#[test]
fn heapless_cap_names_collections() {
    assert_eq!(heapless_cap("Vec"), "Vec<T, N>: ёмкость N на компиляции");
    assert_eq!(
        heapless_cap("String"),
        "String<N>: буфер фиксированной длины"
    );
    assert_eq!(heapless_cap("Deque"), "кольцевой буфер");
    assert_eq!(heapless_cap("IndexMap"), "словарь без аллокатора");
    assert_eq!(heapless_cap("BTreeMap"), "коллекция не описана");
}

#[test]
fn fits_in_static_checks_budget() {
    assert!(fits_in_static(280, 32768));
    assert!(fits_in_static(32768, 32768));
    assert!(!fits_in_static(40960, 32768));
}

#[test]
fn alloc_cost_multiplies_allocations() {
    assert_eq!(alloc_cost(100, 20), 2000);
    assert_eq!(alloc_cost(0, 20), 0);
}

#[test]
fn overflow_behavior_describes_modes() {
    assert_eq!(
        overflow_behavior("plain"),
        "стек портит соседние данные молча"
    );
    assert_eq!(
        overflow_behavior("flip"),
        "flip-link: переполнение — жёсткий отказ"
    );
    assert_eq!(
        overflow_behavior("heapless"),
        "коллекция возвращает Err: отказ как значение"
    );
    assert_eq!(overflow_behavior("magic"), "не описано");
}

#[test]
fn ram_budget_sums_globals() {
    let globals = [("счётчик", 4), ("буфер", 20), ("журнал", 256)];
    assert_eq!(ram_budget(&globals), 280);
    assert_eq!(ram_budget(&[]), 0);
}
