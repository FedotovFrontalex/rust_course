//! Тесты к задаче 5 урока 14.5: макрос `routes!`.

use m14_derive::routes;

routes! {
    home: "/",
    about: "/about",
}

#[test]
fn routes_recognises_known_paths() {
    assert!(matches!(Route::from_path("/"), Some(Route::Home)));
    assert!(matches!(Route::from_path("/about"), Some(Route::About)));
}

#[test]
fn routes_rejects_an_unknown_path() {
    assert!(Route::from_path("/nowhere").is_none());
}
