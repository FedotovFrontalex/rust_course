//! «Менеджер задач»: программа командной строки поверх библиотеки `task-core`.
//!
//! Вся логика — в библиотеке. Здесь только сценарий работы с пользователем:
//! добавить задачи, напечатать отчёты, сохранить и прочитать файл.

use std::error::Error;
use std::process::ExitCode;

use task_core::{ChecklistReport, Manager, PlainReport, Priority, Report};

/// Сценарий демонстрации. Любая ошибка возвращается в `main`.
fn run() -> Result<(), Box<dyn Error>> {
    let mut manager = Manager::new();
    let planned = [
        ("Подготовить отчёт", "высокий", vec!["работа"]),
        ("Купить продукты", "низкий", vec!["дом"]),
        ("Позвонить врачу", "обычный", vec!["дом", "здоровье"]),
        ("Проверить тесты", "высокий", vec!["работа"]),
    ];
    for (title, label, tags) in planned {
        let priority = Priority::try_from(label)?;
        let id = manager.add(title, priority, &tags)?;
        println!(
            "Добавлена задача #{} с приоритетом «{}»",
            id,
            manager[id].priority.label()
        );
    }
    manager.complete(3)?;
    println!("Задача #3 выполнена");
    println!();
    let reports: Vec<Box<dyn Report>> = vec![Box::new(PlainReport), Box::new(ChecklistReport)];
    for report in &reports {
        println!("{}", report.render(&manager));
    }
    let home = task_core::stats_of(&manager.with_tag("дом"));
    let work = task_core::stats_of(&manager.with_tag("работа"));
    let total = home + work;
    println!(
        "По меткам «дом» и «работа»: не выполнено {}, выполнено {}",
        total.todo, total.done
    );
    manager.save("tasks.txt")?;
    let loaded = Manager::load("tasks.txt")?;
    println!("Из файла прочитано задач: {}", loaded.len());
    match loaded.complete(99) {
        Ok(()) => println!("Задача #99 выполнена"),
        Err(error) => println!("Ошибка: {}", error),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            println!("Ошибка: {}", error);
            ExitCode::from(1)
        }
    }
}
