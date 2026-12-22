//! Тесты к задачам урока 13.3: небезопасные функции и типажи.

use std::thread;

use super::*;

#[test]
fn swap_unchecked_exchanges_values() {
    let (mut left, mut right) = (1, 2);

    // SAFETY: оба указателя получены из разных живых переменных.
    unsafe { swap_unchecked(&mut left, &mut right) };

    assert_eq!((left, right), (2, 1));
}

#[test]
fn last_returns_the_final_element() {
    assert_eq!(last(&[4, 5, 6]), Some(6));
}

#[test]
fn last_handles_an_empty_slice() {
    assert_eq!(last(&[]), None);
}

#[test]
fn ratio_round_trips_through_bytes() {
    let ratio = Ratio(0x0102);

    // SAFETY: реализация `Ratio` — взаимно обратный перевод `u32`.
    let bytes = unsafe { ratio.to_bytes() };

    assert_eq!(bytes, [2, 1, 0, 0]);

    // SAFETY: любые байты дают корректное значение `Ratio`.
    let back = unsafe { Ratio::from_bytes(bytes) };

    assert_eq!(back, ratio);
}

#[test]
fn owner_travels_to_another_thread() {
    let owner = Owner::new(7);

    let handle = thread::spawn(move || owner.get());

    assert_eq!(handle.join().expect("поток не паниковал"), 7);
}

#[test]
fn flag_maps_any_bytes_to_a_valid_variant() {
    // SAFETY: реализация `Flag` принимает любые байты.
    let off = unsafe { Flag::from_bytes([0; 4]) };
    let on = unsafe { Flag::from_bytes([1, 0, 0, 0]) };
    let odd = unsafe { Flag::from_bytes([7, 0, 0, 0]) };

    assert_eq!((off, on, odd), (Flag::Off, Flag::On, Flag::On));

    // SAFETY: у перечисления два варианта, оба переводятся в байты.
    let bytes = unsafe { on.to_bytes() };

    assert_eq!(bytes, [1, 0, 0, 0]);
}
