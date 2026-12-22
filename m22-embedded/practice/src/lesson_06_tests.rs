//! Тесты к задачам урока 22.6. «Конкурентность без потоков».

use super::*;

#[test]
fn framework_choice_prefers_deadlines() {
    assert_eq!(framework_choice(true, false), "RTIC: приоритеты прерываний");
    assert_eq!(framework_choice(false, true), "Embassy: фьючерсы и таймеры");
    assert_eq!(
        framework_choice(false, false),
        "RTIC: приоритеты прерываний"
    );
}

#[test]
fn embassy_spawn_builds_lines() {
    let names = ["blink", "sensor"];
    assert_eq!(
        embassy_spawn(&names),
        vec![
            String::from("spawner.spawn(blink()).unwrap();"),
            String::from("spawner.spawn(sensor()).unwrap();"),
        ]
    );
    assert!(embassy_spawn(&[]).is_empty());
}

#[test]
fn resource_owner_describes_models() {
    assert_eq!(
        resource_owner("rtic"),
        "ресурсы в app-макросе: доступ по приоритетам"
    );
    assert_eq!(resource_owner("embassy"), "ресурсы по владению и типам");
    assert_eq!(resource_owner("std"), "мьютексы и потоки");
    assert_eq!(resource_owner("tokio"), "модель не описана");
}

#[test]
fn async_sleep_names_apis() {
    assert_eq!(
        async_sleep("embassy"),
        "Timer::after: фьючерс без блокировки"
    );
    assert_eq!(async_sleep("rtic"), "delay или аппаратный таймер");
    assert_eq!(async_sleep("std"), "thread::sleep");
    assert_eq!(async_sleep("magic"), "не описан");
}

#[test]
fn deadline_report_separates_success_and_late() {
    let tasks = [("счётчик", 40, 100), ("печать", 150, 100)];
    assert_eq!(
        deadline_report(&tasks),
        vec![
            String::from("счётчик: успевает"),
            String::from("печать: опоздание"),
        ]
    );
    assert!(deadline_report(&[]).is_empty());
}
