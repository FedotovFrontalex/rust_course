//! Тесты к задачам урока 25.5. «DataFusion».

use super::*;

#[test]
fn query_stage_names_stages() {
    assert_eq!(query_stage("parse"), "разбор SQL");
    assert_eq!(query_stage("logical"), "логический план");
    assert_eq!(query_stage("optimized"), "после оптимизатора");
    assert_eq!(query_stage("physical"), "физический план и исполнение");
    assert_eq!(query_stage("magic"), "стадия не описана");
}

#[test]
fn table_registration_maps_sources() {
    assert_eq!(table_registration("parquet"), "register_parquet");
    assert_eq!(table_registration("csv"), "register_csv");
    assert_eq!(table_registration("ipc"), "register_ipc");
    assert_eq!(table_registration("mysql"), "источник не описан");
}

#[test]
fn plan_pushes_filter_down() {
    let pushed = ["ParquetScan(filter=age>25)"];
    assert!(plan_pushes_filter(&pushed));
    let separate = ["Filter", "ParquetScan"];
    assert!(!plan_pushes_filter(&separate));
}

#[test]
fn engine_choice_matches_consumer() {
    assert_eq!(engine_choice("analyst"), "DataFusion: SQL");
    assert_eq!(engine_choice("rust_code"), "Polars: выражения");
    assert_eq!(engine_choice("java"), "потребитель не описан");
}

#[test]
fn udf_signature_builds_args() {
    assert_eq!(udf_signature("cbrt", 3), "cbrt(арг1, арг2, арг3)");
    assert_eq!(udf_signature("now", 0), "now()");
}
