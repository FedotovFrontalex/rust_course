//! Тесты свойств: инварианты библиотеки на случайных данных.

use proptest::prelude::*;
use settings::Settings;

proptest! {
    /// Разбор не паникует ни на каком тексте — хотя бы потому, что режет его по строкам.
    #[test]
    fn parse_never_panics(text in any::<String>()) {
        let _ = Settings::parse(&text);
    }

    /// Что записали через `set`, то и читается обратно.
    #[test]
    fn set_then_get_returns_the_same_number(key in "[a-z][a-z_]{0,7}", number in -1000i64..1000) {
        let mut settings = Settings::default();
        prop_assert_eq!(settings.set(&key, number), Ok(()));
        prop_assert_eq!(settings.get::<i64>(&key), Ok(number));
    }

    #[test]
    fn text_values_survive_write_and_read(text in "[^\\n]{0,40}") {
        let mut settings = Settings::default();
        settings.set("title", text.clone()).expect("ключ корректен");

        let again = Settings::parse(&settings.to_text()).expect("запись читается");

        prop_assert_eq!(again.get("title"), Ok(text));
    }

    #[test]
    fn single_line_documents_round_trip(text in "[a-z]{1,8} = (-?[0-9]{1,3}|true|false)\n") {
        let settings = Settings::parse(&text).expect("документ корректен");
        prop_assert_eq!(Settings::parse(&settings.to_text()), Ok(settings));
    }
}
