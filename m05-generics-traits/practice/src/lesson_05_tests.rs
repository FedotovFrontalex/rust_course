//! Тесты к задачам урока 5.5.

use super::*;

#[test]
fn shape_names_and_areas() {
    let rect = Rect {
        width: 3.0,
        height: 4.0,
    };
    let circle = Circle { radius: 1.0 };
    assert_eq!(rect.name(), "прямоугольник 3 на 4");
    assert_eq!(rect.area(), 12.0);
    assert_eq!(circle.name(), "круг радиуса 1");
    assert!(circle.area() > 3.14 && circle.area() < 3.15);
}

#[test]
fn total_area_adds_different_shapes() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rect {
            width: 3.0,
            height: 4.0,
        }),
        Box::new(Circle { radius: 1.0 }),
    ];
    let total = total_area(&shapes);
    assert!(total > 15.14 && total < 15.15);
}

#[test]
fn make_shape_chooses_by_word() {
    assert_eq!(make_shape("круг").name(), "круг радиуса 1");
    assert_eq!(make_shape("квадрат").name(), "прямоугольник 1 на 1");
    assert_eq!(make_shape("квадрат").area(), 1.0);
}

#[test]
fn largest_shape_finds_biggest() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rect {
            width: 3.0,
            height: 4.0,
        }),
        Box::new(Rect {
            width: 2.0,
            height: 2.0,
        }),
    ];
    assert_eq!(largest_shape(&shapes).name(), "прямоугольник 3 на 4");
}

#[test]
fn zoo_collects_different_animals() {
    let mut zoo = Zoo::new();
    zoo.add(Box::new(Cat {
        name: String::from("Мурка"),
    }));
    zoo.add(Box::new(Dog {
        name: String::from("Шарик"),
    }));
    assert_eq!(zoo.names(), ["Мурка", "Шарик"]);
}
