//! Тесты к задачам урока 4.7.
//!
//! Задачи 4 и 5 читают файлы. Тесты создают нужные файлы во временной папке
//! операционной системы и удаляют их после проверки.

use super::*;
use std::env::temp_dir;
use std::fs;

#[test]
fn validate_login_accepts_good_login() {
    assert_eq!(validate_login("кот"), Ok(()));
    assert_eq!(validate_login("bookworm"), Ok(()));
}

#[test]
fn validate_login_rejects_short_login() {
    assert_eq!(
        validate_login("ко"),
        Err(String::from("логин короче трёх символов"))
    );
    assert_eq!(
        validate_login(""),
        Err(String::from("логин короче трёх символов"))
    );
}

#[test]
fn validate_login_rejects_spaces() {
    assert_eq!(
        validate_login("кот пёс"),
        Err(String::from("логин содержит пробел"))
    );
}

#[test]
fn parse_record_reads_name_and_age() {
    assert_eq!(parse_record("Мария;30"), Ok((String::from("Мария"), 30)));
}

#[test]
fn parse_record_reports_missing_separator() {
    assert_eq!(parse_record("Борис"), Err(String::from("нет знака ;")));
}

#[test]
fn parse_record_reports_bad_age() {
    let error = parse_record("Вера;много").unwrap_err();
    assert!(error.starts_with("возраст не разобран"));
}

#[test]
fn average_returns_mean() {
    assert_eq!(average(&[4, 6]), Ok(5.0));
    assert_eq!(average(&[1, 2]), Ok(1.5));
}

#[test]
fn average_rejects_empty_slice() {
    assert_eq!(average(&[]), Err(String::from("нет чисел")));
}

#[test]
fn total_bytes_sums_file_sizes() {
    let first = temp_dir().join("rust-course-m04-first.txt");
    let second = temp_dir().join("rust-course-m04-second.txt");
    fs::write(&first, "кот").expect("не удалось создать временный файл");
    fs::write(&second, "пёс").expect("не удалось создать временный файл");
    let first_text = first.to_str().expect("путь не является UTF-8");
    let second_text = second.to_str().expect("путь не является UTF-8");
    let total = total_bytes(&[first_text, second_text]);
    fs::remove_file(&first).expect("не удалось удалить временный файл");
    fs::remove_file(&second).expect("не удалось удалить временный файл");
    assert_eq!(total, Ok(12));
}

#[test]
fn total_bytes_reports_missing_file() {
    let missing = temp_dir().join("rust-course-m04-absent.txt");
    fs::remove_file(&missing).ok();
    let path = missing.to_str().expect("путь не является UTF-8");
    let expected = format!("не удалось прочитать «{}»", path);
    assert_eq!(total_bytes(&[path]), Err(expected));
}

#[test]
fn load_numbers_reads_lines() {
    let file = temp_dir().join("rust-course-m04-numbers.txt");
    fs::write(&file, "10\n20\n30\n").expect("не удалось создать временный файл");
    let path = file.to_str().expect("путь не является UTF-8");
    let numbers = load_numbers(path);
    fs::remove_file(&file).expect("не удалось удалить временный файл");
    assert_eq!(numbers, Ok(vec![10, 20, 30]));
}

#[test]
fn load_numbers_reports_bad_line() {
    let file = temp_dir().join("rust-course-m04-bad.txt");
    fs::write(&file, "10\nкот\n").expect("не удалось создать временный файл");
    let path = file.to_str().expect("путь не является UTF-8");
    let numbers = load_numbers(path);
    fs::remove_file(&file).expect("не удалось удалить временный файл");
    assert_eq!(numbers, Err(String::from("строка 2 — не число")));
}

#[test]
fn load_numbers_reports_missing_file() {
    let missing = temp_dir().join("rust-course-m04-none.txt");
    fs::remove_file(&missing).ok();
    let path = missing.to_str().expect("путь не является UTF-8");
    let error = load_numbers(path).unwrap_err();
    assert!(error.starts_with("не удалось прочитать"));
}
