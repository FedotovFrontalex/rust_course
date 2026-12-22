//! Тесты к практическим задачам экзамена Модуля 14.

use m14_derive::{IsDefault, plural};

fn probe(calls: &mut u8, value: Option<u8>) -> Option<u8> {
    *calls += 1;
    value
}

#[test]
fn first_some_returns_the_first_filled_option() {
    assert_eq!(first_some!(Some(1), Some(2), None), Some(1));
    assert_eq!(first_some!(None::<u8>, None, Some(3)), Some(3));
}

#[test]
fn first_some_returns_none_when_nothing_is_found() {
    assert_eq!(first_some!(None::<u8>, None, None), None);
    assert_eq!(first_some!(None::<u8>), None);
    assert_eq!(first_some!(None::<u8>, None,), None);
}

#[test]
fn first_some_evaluates_only_what_is_needed() {
    let mut calls = 0;

    let found = first_some!(
        probe(&mut calls, None),
        probe(&mut calls, Some(7)),
        probe(&mut calls, Some(9))
    );

    assert_eq!(found, Some(7));
    assert_eq!(calls, 2);
}

#[derive(Debug, Default, PartialEq, IsDefault)]
struct Settings {
    theme: String,
    volume: u8,
    muted: bool,
}

#[derive(Debug, Default, PartialEq, IsDefault)]
struct Window {
    width: u16,
    #[is_default(skip)]
    height: u16,
}

#[derive(Debug, Default, PartialEq, IsDefault)]
struct Marker;

#[test]
fn is_default_accepts_a_fresh_value() {
    assert!(Settings::default().is_default());
    assert!(Window::default().is_default());
}

#[test]
fn is_default_notices_any_changed_field() {
    let settings = Settings {
        volume: 20,
        ..Settings::default()
    };
    assert!(!settings.is_default());

    let settings = Settings {
        theme: String::from("тёмная"),
        ..Settings::default()
    };
    assert!(!settings.is_default());

    let settings = Settings {
        muted: true,
        ..Settings::default()
    };
    assert!(!settings.is_default());
}

#[test]
fn is_default_skips_the_marked_field() {
    let window = Window {
        height: 900,
        ..Window::default()
    };
    assert!(window.is_default());

    let window = Window {
        width: 800,
        height: 900,
    };
    assert!(!window.is_default());
}

#[test]
fn is_default_accepts_a_unit_struct() {
    assert!(Marker.is_default());
}

#[test]
fn plural_picks_the_form_by_the_last_digits() {
    assert_eq!(plural!(1, "файл", "файла", "файлов"), "файл");
    assert_eq!(plural!(2, "файл", "файла", "файлов"), "файла");
    assert_eq!(plural!(4, "файл", "файла", "файлов"), "файла");
    assert_eq!(plural!(5, "файл", "файла", "файлов"), "файлов");
    assert_eq!(plural!(0, "файл", "файла", "файлов"), "файлов");
}

#[test]
fn plural_handles_the_teens() {
    assert_eq!(plural!(11, "файл", "файла", "файлов"), "файлов");
    assert_eq!(plural!(12, "файл", "файла", "файлов"), "файлов");
    assert_eq!(plural!(14, "файл", "файла", "файлов"), "файлов");
    assert_eq!(plural!(111, "файл", "файла", "файлов"), "файлов");
}

#[test]
fn plural_starts_again_after_every_ten() {
    assert_eq!(plural!(21, "файл", "файла", "файлов"), "файл");
    assert_eq!(plural!(22, "файл", "файла", "файлов"), "файла");
    assert_eq!(plural!(24, "файл", "файла", "файлов"), "файла");
    assert_eq!(plural!(25, "файл", "файла", "файлов"), "файлов");
}

#[test]
fn plural_accepts_a_computed_count() {
    let files = ["a.txt", "b.txt", "c.txt", "d.txt"];

    assert_eq!(plural!(files.len(), "файл", "файла", "файлов"), "файла");
}
