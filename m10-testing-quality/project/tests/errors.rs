//! Каждая причина ошибки разбора проверена отдельно: строка, причина, сообщение.

use settings::{ParseKind, Settings};

/// Склеивает строки, добавляя перевод после каждой.
fn lines(parts: &[&str]) -> String {
    parts.iter().map(|part| format!("{part}\n")).collect()
}

#[test]
fn every_parse_error_names_its_line() {
    let cases: [(&str, usize, ParseKind, &str); 7] = [
        (
            "port 8080",
            1,
            ParseKind::MissingEquals,
            "ожидалась строка «ключ = значение»",
        ),
        (
            "[server]\nname = \"открыта\n",
            2,
            ParseKind::UnclosedQuote,
            "не закрыта кавычка",
        ),
        (
            "n = 99999999999999999999",
            1,
            ParseKind::BadNumber,
            "число не помещается в диапазон i64",
        ),
        (
            "[server",
            1,
            ParseKind::BadSectionHeader,
            "некорректный заголовок секции",
        ),
        ("= 5", 1, ParseKind::BadKey, "некорректное имя ключа"),
        (
            "[server]\nport = 1\nport = 2",
            3,
            ParseKind::DuplicateKey {
                key: String::from("port"),
            },
            "ключ «port» повторяется",
        ),
        (
            "[a]\n[a]",
            2,
            ParseKind::DuplicateSection {
                name: String::from("a"),
            },
            "секция «a» повторяется",
        ),
    ];

    for (text, line, kind, description) in cases {
        let error = Settings::parse(text).expect_err("образец с ошибкой");
        assert_eq!(error.line(), line, "строка ошибки в тексте {text:?}");
        assert_eq!(error.kind(), &kind, "причина ошибки в тексте {text:?}");
        assert_eq!(error.to_string(), format!("строка {line}: {description}"));
    }
}

#[test]
fn line_numbers_count_comments_and_blanks() {
    let text = lines(&[
        "# комментарий",
        "",
        "[server]",
        "port = 8080",
        "  # ещё комментарий",
        "host",
    ]);
    let error = Settings::parse(&text).expect_err("в последней строке нет знака равенства");

    assert_eq!(error.line(), 6);
}

#[test]
fn only_the_first_error_is_reported() {
    let text = lines(&["[server]", "port", "host"]);
    let error = Settings::parse(&text).expect_err("в тексте две ошибки");

    assert_eq!(error.line(), 2);
}
