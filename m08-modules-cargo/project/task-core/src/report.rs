//! Отчёты о задачах: общий типаж и два готовых отчёта.

use crate::manager::Manager;
use crate::task::Status;

/// Отчёт о задачах. Общий вид задаёт метод по умолчанию.
pub trait Report {
    /// Заголовок отчёта.
    fn title(&self) -> String;

    /// Строки отчёта по задачам менеджера.
    fn lines(&self, manager: &Manager) -> Vec<String>;

    /// Готовый текст отчёта: заголовок и строки.
    fn render(&self, manager: &Manager) -> String {
        let mut text = format!("== {} ==\n", self.title());
        for line in self.lines(manager) {
            text.push_str(&line);
            text.push('\n');
        }
        text
    }
}

/// Простой список задач.
pub struct PlainReport;

impl Report for PlainReport {
    fn title(&self) -> String {
        String::from("Все задачи")
    }

    fn lines(&self, manager: &Manager) -> Vec<String> {
        let mut lines = Vec::new();
        for task in manager.sorted() {
            lines.push(format!(
                "#{} «{}» — {}",
                task.id,
                task.title,
                task.priority.label()
            ));
        }
        lines
    }
}

/// Чек-лист с отметками о выполнении.
pub struct ChecklistReport;

impl Report for ChecklistReport {
    fn title(&self) -> String {
        String::from("Чек-лист")
    }

    fn lines(&self, manager: &Manager) -> Vec<String> {
        let mut lines = Vec::new();
        for task in manager.sorted() {
            let mark = if task.status == Status::Done {
                "[x]"
            } else {
                "[ ]"
            };
            lines.push(format!("{} #{} {}", mark, task.id, task.title));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::Priority;

    /// Менеджер с двумя задачами.
    fn sample() -> Manager {
        let mut manager = Manager::new();
        manager
            .add("Отчёт", Priority::High, &["работа"])
            .expect("задача добавляется");
        manager
            .add("Продукты", Priority::Low, &["дом"])
            .expect("задача добавляется");
        manager
    }

    #[test]
    fn plain_report_lists_titles() {
        let text = PlainReport.render(&sample());
        assert_eq!(
            text,
            "== Все задачи ==\n#1 «Отчёт» — высокий\n#2 «Продукты» — низкий\n"
        );
    }

    #[test]
    fn checklist_marks_done_tasks() {
        let mut manager = sample();
        manager.complete(2).expect("задача есть");
        let text = ChecklistReport.render(&manager);
        assert_eq!(text, "== Чек-лист ==\n[ ] #1 Отчёт\n[x] #2 Продукты\n");
    }

    #[test]
    fn empty_manager_gives_only_a_title() {
        let manager = Manager::new();
        assert_eq!(PlainReport.render(&manager), "== Все задачи ==\n");
    }
}
