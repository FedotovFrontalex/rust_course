//! Тесты к задачам урока 3.2.

use super::*;

#[test]
fn area_multiplies_sides() {
    let rect = Rect {
        width: 30,
        height: 50,
    };
    assert_eq!(rect.area(), 1500);
    assert_eq!(
        Rect {
            width: 7,
            height: 0
        }
        .area(),
        0
    );
}

#[test]
fn perimeter_doubles_sum_of_sides() {
    let rect = Rect {
        width: 30,
        height: 50,
    };
    assert_eq!(rect.perimeter(), 160);
}

#[test]
fn scale_multiplies_both_sides() {
    let mut rect = Rect {
        width: 30,
        height: 50,
    };
    rect.scale(2);
    assert_eq!(rect.width, 60);
    assert_eq!(rect.height, 100);
}

#[test]
fn square_creates_rect_with_equal_sides() {
    let rect = Rect::square(40);
    assert_eq!(rect.width, 40);
    assert_eq!(rect.height, 40);
    assert_eq!(rect.area(), 1600);
}

#[test]
fn fits_inside_compares_both_sides() {
    let small = Rect {
        width: 30,
        height: 50,
    };
    let fitting = Rect {
        width: 40,
        height: 60,
    };
    let narrow = Rect {
        width: 20,
        height: 100,
    };
    assert!(small.fits_inside(&fitting));
    assert!(small.fits_inside(&small));
    assert!(!small.fits_inside(&narrow));
}
