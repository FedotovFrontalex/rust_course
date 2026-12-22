//! Тесты к практическим задачам экзамена Модуля 13.

use std::ffi::{CStr, CString};

use super::*;

#[test]
fn find_returns_the_first_match() {
    assert_eq!(find(3, &[1, 2, 3, 3]), Some(2));
    assert_eq!(find(1, &[1, 2, 3]), Some(0));
}

#[test]
fn find_reports_a_missing_value() {
    assert_eq!(find(9, &[1, 2, 3]), None);
    assert_eq!(find(1, &[]), None);
}

#[test]
fn thirds_returns_disjoint_mutable_parts() {
    let mut values = [1, 2, 3, 4, 5, 6];

    let (first, _, third) = thirds(&mut values).expect("длина кратна трём");

    assert_eq!((first.len(), third.len()), (2, 2));
    first[0] = 10;
    third[1] = 60;
    drop((first, third));

    assert_eq!(values, [10, 2, 3, 4, 5, 60]);
}

#[test]
fn thirds_accepts_an_empty_slice() {
    let mut values: Vec<i32> = Vec::new();

    let (first, second, third) = thirds(&mut values).expect("ноль кратен трём");

    assert!(first.is_empty() && second.is_empty() && third.is_empty());
}

#[test]
fn thirds_rejects_a_length_not_divisible_by_three() {
    let mut values = [1, 2];

    assert!(thirds(&mut values).is_none());
}

#[test]
fn count_vowels_counts_english_vowels() {
    let text = CString::new("hello").expect("без нулевых байтов");

    // SAFETY: указатель получен из живой строки C.
    assert_eq!(unsafe { count_vowels(text.as_ptr()) }, 2);
}

#[test]
fn count_vowels_handles_an_empty_string() {
    let text = c"";

    // SAFETY: указатель получен из живой строки C.
    assert_eq!(unsafe { count_vowels(text.as_ptr()) }, 0);
}

#[test]
fn count_vowels_reports_broken_input() {
    // SAFETY: байты заканчиваются нулём, внутри нулей нет.
    let broken = unsafe { CStr::from_bytes_with_nul_unchecked(b"\xff\0") };

    // SAFETY: указатель получен из живой строки C; нулевой указатель функция допускает.
    unsafe {
        assert_eq!(count_vowels(broken.as_ptr()), -1);
        assert_eq!(count_vowels(std::ptr::null()), -1);
    }
}

#[test]
fn count_vowels_uses_the_c_calling_convention() {
    let function: unsafe extern "C" fn(*const c_char) -> c_int = count_vowels;

    // SAFETY: нулевой указатель функция допускает.
    assert_eq!(unsafe { function(std::ptr::null()) }, -1);
}
