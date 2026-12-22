//! Тесты к задачам урока 6.6.

use super::*;

fn sample_group() -> Group {
    let mut members = Vec::new();
    members.push(String::from("Анна"));
    members.push(String::from("Борис"));
    Group::new(members)
}

#[test]
fn countdown_counts_down_to_one() {
    let mut countdown = Countdown { remaining: 3 };
    assert_eq!(countdown.next(), Some(3));
    assert_eq!(countdown.next(), Some(2));
    assert_eq!(countdown.next(), Some(1));
    assert_eq!(countdown.next(), None);
}

#[test]
fn countdown_gets_adapter_methods() {
    let values: Vec<u32> = Countdown { remaining: 3 }.collect();
    assert_eq!(values, vec![3, 2, 1]);
    let sum: u32 = Countdown { remaining: 4 }.sum();
    assert_eq!(sum, 10);
}

#[test]
fn group_iter_walks_members() {
    let group = sample_group();
    let mut names = Vec::new();
    for name in group.iter() {
        names.push(name.clone());
    }
    assert_eq!(names, vec![String::from("Анна"), String::from("Борис")]);
}

#[test]
fn group_walks_by_reference() {
    let group = sample_group();
    let mut count = 0;
    for _name in &group {
        count += 1;
    }
    assert_eq!(count, 2);
    assert_eq!((&group).into_iter().count(), 2);
}

#[test]
fn evens_up_to_stops_before_limit() {
    assert_eq!(evens_up_to(7).collect::<Vec<u32>>(), vec![0, 2, 4, 6]);
    assert_eq!(evens_up_to(0).count(), 0);
}

#[test]
fn words_longer_than_filters_short_words() {
    let words: Vec<&str> = words_longer_than("кот бегемот пёсик", 3).collect();
    assert_eq!(words, vec!["бегемот", "пёсик"]);
    assert_eq!(words_longer_than("кот бегемот", 10).count(), 0);
}

#[test]
fn non_empty_lines_skips_blank_lines() {
    let lines: Vec<&str> = NonEmptyLines::new("кот\n\n  \nпёс\n").collect();
    assert_eq!(lines, vec!["кот", "пёс"]);
    assert_eq!(NonEmptyLines::new("").count(), 0);
}
