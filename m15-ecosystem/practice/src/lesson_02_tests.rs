//! Тесты к задачам урока 15.2. «CLI».

use std::io::Cursor;

use super::*;

fn stream(text: &str) -> Cursor<Vec<u8>> {
    Cursor::new(text.as_bytes().to_vec())
}

#[test]
fn greet_shouts_with_the_long_flag() {
    let args = GreetArgs::try_parse_from(["greet", "Анна", "--shout"]).expect("аргументы верны");

    assert_eq!(greeting(&args), "ПРИВЕТ, АННА!");
}

#[test]
fn greet_shouts_with_the_short_flag() {
    let args = GreetArgs::try_parse_from(["greet", "Анна", "-s"]).expect("аргументы верны");

    assert_eq!(greeting(&args), "ПРИВЕТ, АННА!");
}

#[test]
fn greet_is_polite_without_the_flag() {
    let args = GreetArgs::try_parse_from(["greet", "Анна"]).expect("аргументы верны");

    assert_eq!(greeting(&args), "привет, Анна!");
}

#[test]
fn greet_requires_a_name() {
    assert!(GreetArgs::try_parse_from(["greet"]).is_err());
}

#[test]
fn repeat_repeats_with_a_prefix() {
    let args = RepeatArgs::try_parse_from(["repeat", "ля", "--count", "3", "--prefix", "Раз: "])
        .expect("аргументы верны");

    assert_eq!(lines(&args), ["Раз: ля", "Раз: ля", "Раз: ля"]);
}

#[test]
fn repeat_accepts_short_forms() {
    let args = RepeatArgs::try_parse_from(["repeat", "ля", "-c", "2", "-p", "» "])
        .expect("аргументы верны");

    assert_eq!(lines(&args), ["» ля", "» ля"]);
}

#[test]
fn repeat_defaults_to_a_single_line() {
    let args = RepeatArgs::try_parse_from(["repeat", "ля"]).expect("аргументы верны");

    assert_eq!(lines(&args), ["ля"]);
}

#[test]
fn repeat_can_repeat_zero_times() {
    let args = RepeatArgs::try_parse_from(["repeat", "ля", "-c", "0"]).expect("аргументы верны");

    assert!(lines(&args).is_empty());
}

#[test]
fn todo_adds_a_task() {
    let args = TodoArgs::try_parse_from(["todo", "add", "купить хлеб"]).expect("аргументы верны");

    assert_eq!(describe(&args), "добавить: купить хлеб");
}

#[test]
fn todo_removes_a_task() {
    let args = TodoArgs::try_parse_from(["todo", "remove", "старое"]).expect("аргументы верны");

    assert_eq!(describe(&args), "удалить: старое");
}

#[test]
fn quiet_leaves_only_the_text() {
    let long = TodoArgs::try_parse_from(["todo", "--quiet", "add", "купить хлеб"])
        .expect("аргументы верны");
    let short = TodoArgs::try_parse_from(["todo", "-q", "add", "хлеб"]).expect("аргументы верны");

    assert_eq!(describe(&long), "купить хлеб");
    assert_eq!(describe(&short), "хлеб");
}

#[test]
fn unknown_subcommand_is_an_error() {
    assert!(TodoArgs::try_parse_from(["todo", "drop"]).is_err());
}

#[test]
fn upper_lines_converts_every_line() {
    let mut input = stream("привет\nмир\n");
    let mut output = Vec::new();

    upper_lines(&mut input, &mut output).expect("потоки работают");

    let text = String::from_utf8(output).expect("это UTF-8");
    assert_eq!(text, "ПРИВЕТ\nМИР\n");
}

#[test]
fn upper_lines_finishes_a_line_without_a_newline() {
    let mut input = stream("хвост");
    let mut output = Vec::new();

    upper_lines(&mut input, &mut output).expect("потоки работают");

    assert_eq!(output, "ХВОСТ\n".as_bytes());
}

#[test]
fn upper_lines_accepts_an_empty_stream() {
    let mut input = stream("");
    let mut output = Vec::new();

    upper_lines(&mut input, &mut output).expect("потоки работают");

    assert!(output.is_empty());
}

#[test]
fn upper_lines_reports_broken_utf8() {
    let mut input = Cursor::new(vec![0xff, b'\n']);
    let mut output = Vec::new();

    assert!(upper_lines(&mut input, &mut output).is_err());
}

#[test]
fn bar_is_empty_at_the_start() {
    assert_eq!(bar(0, 10, 10), "[----------] 0%");
}

#[test]
fn bar_is_full_at_the_end() {
    assert_eq!(bar(10, 10, 10), "[##########] 100%");
}

#[test]
fn bar_rounds_down() {
    assert_eq!(bar(3, 10, 20), "[######--------------] 30%");
    assert_eq!(bar(7, 10, 20), "[##############------] 70%");
}

#[test]
fn bar_clamps_a_step_past_the_total() {
    assert_eq!(bar(7, 5, 10), "[##########] 100%");
}

#[test]
fn bar_survives_zero_total() {
    assert_eq!(bar(0, 0, 4), "[----] 0%");
}
