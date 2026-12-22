//! Тесты к задачам урока 25.2. «Polars».

use super::*;

#[test]
fn frame_mode_names_paradigms() {
    assert_eq!(frame_mode("eager"), "DataFrame: каждый шаг сразу");
    assert_eq!(
        frame_mode("lazy"),
        "LazyFrame: план + collect + оптимизатор"
    );
    assert_eq!(frame_mode("spark"), "режим не описан");
}

#[test]
fn expr_description_builds_strings() {
    assert_eq!(expr_description("filter", "age"), "filter(age > порог)");
    assert_eq!(expr_description("group", "city"), "group(city)");
    assert_eq!(expr_description("mean", "age"), "mean(age)");
    assert_eq!(expr_description("sqrt", "age"), "операция не описана");
}

#[test]
fn mean_by_group_averages_sorted() {
    let values = [
        (String::from("а"), 10),
        (String::from("б"), 20),
        (String::from("а"), 30),
    ];
    assert_eq!(
        mean_by_group(&values),
        vec![(String::from("а"), 20.0), (String::from("б"), 20.0)]
    );
}

#[test]
fn projected_columns_counts_intersection() {
    let all = ["a", "b", "c"];
    let used = ["b", "d"];
    assert_eq!(projected_columns(&all, &used), 1);
    assert_eq!(projected_columns(&all, &all), 3);
    assert_eq!(projected_columns(&all, &[]), 0);
}

#[test]
fn plan_cost_pushes_filters_down() {
    let with_filter = [("scan", 100), ("filter", 50)];
    assert_eq!(plan_cost(&with_filter), 100);
    let with_join = [("scan", 100), ("join", 50)];
    assert_eq!(plan_cost(&with_join), 150);
}
