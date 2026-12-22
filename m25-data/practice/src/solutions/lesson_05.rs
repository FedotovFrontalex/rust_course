//! Эталонные решения задач урока 25.5. «DataFusion».
//!
//! Собираются только с функцией `solutions`:
//! `cargo test --features solutions lesson_05`.

/// Задача 1. Жизненный цикл запроса.
pub fn query_stage(stage: &str) -> &'static str {
    match stage {
        "parse" => "разбор SQL",
        "logical" => "логический план",
        "optimized" => "после оптимизатора",
        "physical" => "физический план и исполнение",
        _ => "стадия не описана",
    }
}

/// Задача 2. Регистрация таблицы.
pub fn table_registration(source: &str) -> &'static str {
    match source {
        "parquet" => "register_parquet",
        "csv" => "register_csv",
        "ipc" => "register_ipc",
        _ => "источник не описан",
    }
}

/// Задача 3. Проверка плана.
pub fn plan_pushes_filter(plan_lines: &[&str]) -> bool {
    plan_lines
        .iter()
        .any(|line| line.contains("filter="))
}

/// Задача 4. SQL или Polars.
pub fn engine_choice(consumer: &str) -> &'static str {
    match consumer {
        "analyst" => "DataFusion: SQL",
        "rust_code" => "Polars: выражения",
        _ => "потребитель не описан",
    }
}

/// Задача 5 со звёздочкой. UDF-сигнатура.
pub fn udf_signature(name: &str, arity: usize) -> String {
    if arity == 0 {
        return format!("{name}()");
    }
    let args: Vec<String> = (1..=arity).map(|n| format!("арг{n}")).collect();
    format!("{name}({})", args.join(", "))
}

#[cfg(test)]
#[path = "../lesson_05_tests.rs"]
mod tests;
