//! Тесты к практическим задачам экзамена по модулю 9.

use super::*;

#[test]
fn exam_shapes_report_their_area() {
    let rectangle = Rectangle {
        width: 3,
        height: 4,
    };
    let triangle = Triangle {
        base: 6,
        height: 4,
    };
    assert_eq!(rectangle.area(), 12);
    assert_eq!(triangle.area(), 12);
    assert_eq!(describe(&rectangle), "прямоугольник: площадь 12");
    assert_eq!(describe(&triangle), "треугольник: площадь 12");
}

#[test]
fn exam_entry_accepts_anything_and_borrows() {
    let entry = Entry::new("кот пёс")
        .with_tag(String::from("животные"))
        .with_tag("питомцы");
    assert_eq!(entry.find("пёс"), Some("кот пёс"));
    assert_eq!(entry.find(&String::from("питом")), Some("питомцы"));
    assert_eq!(entry.find("бык"), None);
}

#[test]
fn exam_session_moves_between_states() {
    let mut session = Session::start("anna").connect();
    assert_eq!(session.user(), "anna");
    assert_eq!(session.sent(), 0);
    session.send("привет");
    session.send("как дела");
    assert_eq!(session.sent(), 2);
    let offline = session.disconnect();
    assert_eq!(offline.sent(), 2);
    assert_eq!(offline.user(), "anna");
}
