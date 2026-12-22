//! Тесты к задачам урока 21.6. «Фреймворки».

use super::*;

#[test]
fn reactivity_scope_describes_models() {
    assert_eq!(
        reactivity_scope("fine"),
        "перерисовываются только зависимые узлы"
    );
    assert_eq!(reactivity_scope("css"), "модель не описана");
}

#[test]
fn vdom_nodes_sums_levels() {
    assert_eq!(vdom_nodes(2, 2), 7);
    assert_eq!(vdom_nodes(3, 0), 1);
    assert_eq!(vdom_nodes(2, 4), 31);
}

#[test]
fn diff_cost_counts_positions() {
    assert_eq!(diff_cost(&[1, 2, 3], &[1, 9, 3]), 1);
    assert_eq!(diff_cost(&[1], &[1, 2]), 1);
    assert_eq!(diff_cost(&[5], &[5]), 0);
}

#[test]
fn target_of_names_platforms() {
    assert_eq!(target_of("leptos"), "веб и SSR");
    assert_eq!(target_of("yew"), "веб");
    assert_eq!(target_of("dioxus"), "веб, десктоп и мобильные");
    assert_eq!(target_of("react"), "неизвестный фреймворк");
}

#[test]
fn signal_updates_counts_changes() {
    assert_eq!(signal_updates(&[1, 1, 2, 2, 3]), 3);
    assert_eq!(signal_updates(&[]), 0);
    assert_eq!(signal_updates(&[7]), 1);
}
