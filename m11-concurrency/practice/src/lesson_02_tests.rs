//! Тесты к задачам урока 11.2: проверки типажей на этапе компиляции
//! и передача значений между потоками.

use std::sync::Arc;
use std::thread;
use std::thread::ThreadId;

use super::*;

fn require_send<T: Send>() {}
fn require_sync<T: Sync>() {}

#[test]
fn message_can_travel_to_another_thread() {
    require_send::<Message>();
    require_sync::<Message>();

    let message = Message::new("тема", "текст");
    let length = thread::spawn(move || message.length()).join().expect("поток паниковал");

    assert_eq!(length, 9);
}

#[test]
fn message_can_be_shared_by_reference() {
    let message = Arc::new(Message::new("тема", "текст"));

    let handles: Vec<_> = (0..2)
        .map(|_| {
            let message = Arc::clone(&message);
            thread::spawn(move || message.length())
        })
        .collect();

    let lengths: Vec<usize> = handles
        .into_iter()
        .map(|handle| handle.join().expect("поток паниковал"))
        .collect();

    assert_eq!(lengths, [9, 9]);
}

#[test]
fn message_keeps_its_fields() {
    let message = Message::new("тема", "текст");

    assert_eq!(message.title.to_string(), "тема");
    assert_eq!(message.body.as_str(), "текст");
}

#[test]
fn task_runs_in_another_thread() {
    require_send::<Task>();

    let task = Task::new("отчёт", || String::from("готово"));
    let text = thread::spawn(move || format!("{}: {}", task.name, (task.action)()))
        .join()
        .expect("поток паниковал");

    assert_eq!(text, "отчёт: готово");
}

#[test]
fn report_can_be_shared_by_reference() {
    require_send::<Report>();
    require_sync::<Report>();

    let report = Arc::new(Report::new("годовой", vec![1, 2, 3], "Аня"));

    let summaries: Vec<String> = (0..2)
        .map(|_| {
            let report = Arc::clone(&report);
            thread::spawn(move || report.summary())
                .join()
                .expect("поток паниковал")
        })
        .collect();

    assert_eq!(summaries, ["3 строк, автор Аня", "3 строк, автор Аня"]);
    assert_eq!(report.title, "годовой");
    assert_eq!(report.rows, [1, 2, 3]);
}

#[test]
fn compute_elsewhere_returns_the_result() {
    let total = compute_elsewhere(vec![3, 4, 5], |numbers| numbers.iter().sum::<i32>());

    assert_eq!(total, 12);
}

#[test]
fn compute_elsewhere_runs_in_another_thread() {
    let outer = thread::current().id();
    let inner = compute_elsewhere(0, |_| thread::current().id());

    assert_ne!(inner, outer);
}

#[test]
fn map_with_shared_reads_the_shared_value() {
    let alphabet = Arc::new(String::from("абв"));
    let items = vec![
        String::from("абракадабра"),
        String::from("вув"),
        String::from("гд"),
    ];

    let counts = map_with_shared(items, alphabet, |alphabet, word| {
        word.chars()
            .filter(|letter| alphabet.contains(*letter))
            .count()
    });

    assert_eq!(counts, [7, 2, 0]);
}

#[test]
fn map_with_shared_handles_an_empty_list() {
    let counts = map_with_shared(Vec::<String>::new(), Arc::new(0u8), |_, _| 0u8);

    assert!(counts.is_empty());
}
