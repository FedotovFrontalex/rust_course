//! Интеграционные тесты библиотеки `search`: настоящие файлы
//! во временной папке.

use std::fs;
use std::path::Path;

use search::{measure, search_directory};
use tempfile::TempDir;

/// Папка с двумя текстовыми файлами и одним прочим.
fn sample_folder() -> TempDir {
    let folder = TempDir::new().expect("временная папка создаётся");
    fs::create_dir(folder.path().join("trees")).expect("подпапка создаётся");

    fs::write(folder.path().join("fruit.txt"), "банан ананас\nбанан").expect("файл записан");
    fs::write(folder.path().join("trees/trees.txt"), "банан").expect("файл записан");
    fs::write(folder.path().join("trees/ignore.dat"), "банан").expect("файл записан");
    folder
}

#[test]
fn counts_in_every_text_file() {
    let folder = sample_folder();

    let hits = search_directory(folder.path(), "банан", false).expect("поиск идёт");

    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].count, 2);
    assert_eq!(hits[1].count, 1);
    assert_eq!(
        hits[1].path.file_name().unwrap().to_str(),
        Some("trees.txt")
    );
}

#[test]
fn parallel_and_sequential_agree() {
    let folder = sample_folder();

    let sequential = search_directory(folder.path(), "банан", false).expect("поиск идёт");
    let parallel = search_directory(folder.path(), "банан", true).expect("поиск идёт");

    assert_eq!(sequential, parallel);
}

#[test]
fn empty_needle_matches_nothing() {
    let folder = sample_folder();

    let hits = search_directory(folder.path(), "", true).expect("поиск идёт");

    assert!(hits.iter().all(|hit| hit.count == 0));
}

#[test]
fn missing_folder_is_an_error() {
    let result = search_directory(Path::new("нет-такой-папки"), "банан", true);

    assert!(result.is_err());
}

#[test]
fn measurement_reports_both_runs() {
    let folder = sample_folder();

    let measurement = measure(folder.path(), "банан").expect("замер идёт");

    assert!(measurement.speedup().is_finite());
    assert!(measurement.speedup() > 0.0);
}
