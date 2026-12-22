//! Образцы для интеграционных тестов библиотеки `settings`.

use settings::Settings;

/// Текст с корневым параметром и двумя секциями.
pub fn sample_text() -> &'static str {
    concat!(
        "title = \"демонстрация\"\n\n",
        "[server]\nport = 8080\nhost = localhost\n\n",
        "[app]\ndebug = true\nretries = 3\n"
    )
}

/// Настройки, разобранные из `sample_text`.
pub fn sample() -> Settings {
    Settings::parse(sample_text()).expect("образец должен разбираться")
}
