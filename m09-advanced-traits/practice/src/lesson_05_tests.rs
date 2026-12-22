//! Тесты к задачам урока 9.5.

use super::alerts::Priority;
use super::*;

#[test]
fn constructor_takes_anything_convertible() {
    let mut task = Task::new("кот");
    assert_eq!(task.title(), "кот");
    task.rename(String::from("пёс"));
    assert_eq!(task.title(), "пёс");
    assert_eq!(Task::new(String::from("бык")).title(), "бык");
}

#[test]
fn search_accepts_str_and_string() {
    let lines = [
        String::from("кот пёс"),
        String::from("пёс"),
        String::from("бык"),
    ];
    assert_eq!(count_matches(&lines, "пёс"), 2);
    assert_eq!(count_matches(&lines, &String::from("кот")), 1);
    assert_eq!(count_matches(&lines, "лошадка"), 0);
}

#[test]
fn codec_works_through_generics_and_dyn() {
    assert_eq!(encode_generic(&Upper, "кот"), "КОТ");
    assert_eq!(encode_dynamic(&Mask, "кот"), "***");
    let codecs: Vec<Box<dyn Codec>> = vec![Box::new(Upper), Box::new(Mask)];
    assert_eq!(encode_all(&codecs, "кот"), ["КОТ", "***"]);
}

#[test]
fn sealed_trait_extends_only_from_inside() {
    assert_eq!(alerts::Reminder.level(), 0);
    assert_eq!(alerts::Urgent.level(), 2);
}

#[test]
fn starred_picks_a_codec_by_name() {
    assert_eq!(codec_by_name("upper").encode("кот"), "КОТ");
    assert_eq!(codec_by_name("шифр").encode("кот"), "кот");
}
