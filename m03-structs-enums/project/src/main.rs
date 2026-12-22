//! Учёт задач: модель предметной области на типах.
//!
//! Структура `Task` владеет данными задачи. Перечисления `Status` и
//! `Priority` описывают её возможные состояния. Методы меняют состояние
//! только по правилам: например, готовность растёт лишь у задачи в работе.

/// Приоритет задачи.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Priority {
    Low,
    Normal,
    High,
}

impl Priority {
    /// Чем больше вес, тем раньше задача стоит в списке.
    fn weight(self) -> u8 {
        match self {
            Priority::High => 3,
            Priority::Normal => 2,
            Priority::Low => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Priority::High => "высокий",
            Priority::Normal => "обычный",
            Priority::Low => "низкий",
        }
    }
}

/// Статус задачи: не начата, в работе с процентом готовности или завершена.
#[derive(Debug, PartialEq)]
enum Status {
    Todo,
    InProgress(u8),
    Done { score: u8 },
}

/// Задача на доске.
#[derive(Debug)]
struct Task {
    title: String,
    assignee: String,
    priority: Priority,
    status: Status,
}

impl Task {
    /// Создаёт новую задачу со статусом «не начата».
    fn new(title: String, assignee: String, priority: Priority) -> Self {
        Task {
            title,
            assignee,
            priority,
            status: Status::Todo,
        }
    }

    /// Начинает задачу: готовность становится нулевой.
    /// Задача в работе или завершённая не меняется.
    fn start(&mut self) {
        if self.status == Status::Todo {
            self.status = Status::InProgress(0);
        }
    }

    /// Прибавляет готовность задаче в работе. Готовность не превышает 100.
    fn advance(&mut self, percent: u8) {
        match &mut self.status {
            Status::InProgress(current) => {
                let updated = u16::from(*current) + u16::from(percent);
                *current = if updated > 100 {
                    100
                } else {
                    updated as u8
                };
            }
            _ => {}
        }
    }

    /// Завершает задачу с оценкой. Завершённая задача оценки не меняет.
    fn finish(&mut self, score: u8) {
        if !self.is_done() {
            self.status = Status::Done { score };
        }
    }

    fn is_done(&self) -> bool {
        matches!(self.status, Status::Done { .. })
    }

    /// Текстовое описание статуса.
    fn status_label(&self) -> String {
        match &self.status {
            Status::Todo => String::from("не начата"),
            Status::InProgress(percent) => format!("в работе, {}%", percent),
            Status::Done { score } => format!("готово, оценка {}", score),
        }
    }
}

/// Сортирует задачи по приоритету: важные раньше. При равном приоритете
/// порядок не меняется.
fn sort_by_priority(tasks: &mut [Task]) {
    for index in 1..tasks.len() {
        let mut position = index;
        while position > 0
            && tasks[position - 1].priority.weight() < tasks[position].priority.weight()
        {
            tasks.swap(position - 1, position);
            position = position - 1;
        }
    }
}

/// Считает завершённые задачи.
fn count_done(tasks: &[Task]) -> usize {
    let mut count = 0;
    for task in tasks {
        if task.is_done() {
            count = count + 1;
        }
    }
    count
}

/// Печатает доску задач.
fn print_board(tasks: &[Task]) {
    let mut number = 1;
    for task in tasks {
        println!(
            "{}. [{}] {} — {}, {}",
            number,
            task.priority.label(),
            task.title,
            task.assignee,
            task.status_label()
        );
        number = number + 1;
    }
}

fn main() {
    let mut tasks = [
        Task::new(
            String::from("Настроить сборку"),
            String::from("Анна"),
            Priority::High,
        ),
        Task::new(
            String::from("Написать README"),
            String::from("Борис"),
            Priority::Low,
        ),
        Task::new(
            String::from("Проверить тесты"),
            String::from("Вера"),
            Priority::Normal,
        ),
        Task::new(
            String::from("Исправить опечатки"),
            String::from("Анна"),
            Priority::Normal,
        ),
    ];

    tasks[0].start();
    tasks[0].advance(60);
    tasks[1].finish(4);
    tasks[2].start();
    tasks[2].advance(100);
    tasks[2].finish(5);
    tasks[3].start();
    tasks[3].advance(30);

    sort_by_priority(&mut tasks);
    println!("--- Доска задач ---");
    print_board(&tasks);
    println!();
    println!("Завершено задач: {} из {}", count_done(&tasks), tasks.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(priority: Priority) -> Task {
        Task::new(String::from("Задача"), String::from("Анна"), priority)
    }

    #[test]
    fn start_works_only_for_todo() {
        let mut item = task(Priority::Normal);
        item.start();
        assert_eq!(item.status, Status::InProgress(0));
        item.advance(40);
        item.start();
        assert_eq!(item.status, Status::InProgress(40));
    }

    #[test]
    fn advance_is_capped_at_hundred() {
        let mut item = task(Priority::Normal);
        item.start();
        item.advance(70);
        item.advance(70);
        assert_eq!(item.status, Status::InProgress(100));
    }

    #[test]
    fn finish_sets_score_once() {
        let mut item = task(Priority::Normal);
        item.start();
        item.finish(5);
        item.finish(2);
        assert_eq!(item.status, Status::Done { score: 5 });
        assert!(item.is_done());
    }

    #[test]
    fn sort_puts_high_priority_first() {
        let mut items = [
            task(Priority::Low),
            task(Priority::High),
            task(Priority::Normal),
        ];
        sort_by_priority(&mut items);
        assert_eq!(items[0].priority, Priority::High);
        assert_eq!(items[1].priority, Priority::Normal);
        assert_eq!(items[2].priority, Priority::Low);
    }

    #[test]
    fn count_done_counts_finished_tasks() {
        let mut items = [task(Priority::Low), task(Priority::High)];
        assert_eq!(count_done(&items), 0);
        items[1].finish(5);
        assert_eq!(count_done(&items), 1);
    }
}
