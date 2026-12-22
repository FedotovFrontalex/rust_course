//! Тесты к задачам урока 13.6: FFI.

use std::ffi::{CStr, CString};

use super::*;

#[test]
fn absolute_calls_the_c_function() {
    assert_eq!(absolute(-7), Some(7));
    assert_eq!(absolute(0), Some(0));
    assert_eq!(absolute(42), Some(42));
}

#[test]
fn absolute_refuses_the_unrepresentable_value() {
    assert_eq!(absolute(i32::MIN), None);
}

#[test]
fn c_length_counts_bytes() {
    assert_eq!(c_length("привет"), Some(12));
    assert_eq!(c_length(""), Some(0));
}

#[test]
fn c_length_rejects_an_inner_nul() {
    assert_eq!(c_length("a\0b"), None);
}

#[test]
fn word_count_counts_words_of_a_c_string() {
    let text = CString::new("uno dos tres").expect("без нулевых байтов");

    // SAFETY: указатель получен из живой строки C.
    let count = unsafe { word_count(text.as_ptr()) };

    assert_eq!(count, 3);
}

#[test]
fn word_count_reports_broken_input() {
    let empty = c"";

    // SAFETY: байты заканчиваются нулём, внутри нулей нет.
    let broken = unsafe { CStr::from_bytes_with_nul_unchecked(b"\xff\0") };

    // SAFETY: указатели получены из живых строк; нулевой указатель функция допускает.
    unsafe {
        assert_eq!(word_count(empty.as_ptr()), 0);
        assert_eq!(word_count(broken.as_ptr()), -1);
        assert_eq!(word_count(std::ptr::null()), -1);
    }
}

#[test]
fn word_count_uses_the_c_calling_convention() {
    let function: unsafe extern "C" fn(*const c_char) -> c_int = word_count;

    // SAFETY: нулевой указатель функция допускает.
    assert_eq!(unsafe { function(std::ptr::null()) }, -1);
}

#[test]
fn sum_adds_the_elements() {
    let values = [1, 2, 3];

    // SAFETY: в массиве три элемента.
    assert_eq!(unsafe { sum(values.as_ptr(), 3) }, 6);
}

#[test]
fn sum_reports_broken_input() {
    let values = [1, 2, 3];

    // SAFETY: нулевой указатель и неположительное количество функция допускает.
    unsafe {
        assert_eq!(sum(std::ptr::null(), 3), 0);
        assert_eq!(sum(values.as_ptr(), 0), 0);
        assert_eq!(sum(values.as_ptr(), -1), 0);
    }
}

#[test]
fn sum_reports_an_overflow() {
    let values = [i32::MAX, 1];

    // SAFETY: в массиве два элемента.
    assert_eq!(unsafe { sum(values.as_ptr(), 2) }, 0);
}

#[test]
fn sum_uses_the_c_calling_convention() {
    let function: unsafe extern "C" fn(*const c_int, c_int) -> c_int = sum;

    // SAFETY: нулевой указатель функция допускает.
    assert_eq!(unsafe { function(std::ptr::null(), 1) }, 0);
}

#[test]
fn average_divides_the_total() {
    let values = [2, 4, 6];

    // SAFETY: в массиве три элемента.
    assert_eq!(unsafe { average(values.as_ptr(), 3) }, 4);
}

#[test]
fn average_reports_broken_input() {
    let values = [2, 4, 6];

    // SAFETY: нулевой указатель и нулевое количество функция допускает.
    unsafe {
        assert_eq!(average(std::ptr::null(), 3), i32::MIN);
        assert_eq!(average(values.as_ptr(), 0), i32::MIN);
    }
}
