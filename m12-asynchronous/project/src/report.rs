//! Отчёт: результат каждого адреса и итог сборки.

use std::time::Duration;

use crate::fetch::Failure;

/// Результат одного адреса.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Тело скачано; поле — число байтов.
    Downloaded { bytes: usize },
    /// Источник сообщил об ошибке.
    Failed(Failure),
    /// Время на запрос истекло.
    TimedOut,
    /// Запрос остановлен сигналом отмены.
    Cancelled,
}

/// Одна строка отчёта: адрес, результат и затраченное время.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Адрес, который скачивали.
    pub url: String,
    /// Чем закончился запрос.
    pub outcome: Outcome,
    /// Сколько времени занял запрос — или ожидание сигнала.
    pub elapsed: Duration,
}

/// Отчёт о сборке: строки в порядке адресов и общее время.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Результаты в том же порядке, что и адреса на входе.
    pub lines: Vec<Line>,
    /// Время всей сборки.
    pub elapsed: Duration,
}

impl Report {
    /// Число скачанных адресов.
    pub fn downloaded(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| matches!(line.outcome, Outcome::Downloaded { .. }))
            .count()
    }

    /// Суммарное число скачанных байтов.
    pub fn total_bytes(&self) -> usize {
        let mut total = 0;

        for line in &self.lines {
            if let Outcome::Downloaded { bytes } = &line.outcome {
                total += bytes;
            }
        }

        total
    }

    /// Число адресов, остановленных сигналом.
    pub fn cancelled(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.outcome == Outcome::Cancelled)
            .count()
    }

    /// Готовый текст отчёта: по строке на адрес и итоговая строка.
    pub fn render(&self) -> String {
        let width = self.width();
        let mut text: Vec<String> = self.lines.iter().map(|line| line.text(width)).collect();

        text.push(format!(
            "скачано {} из {}, {} байт, отменено {}, время {:.2} с",
            self.downloaded(),
            self.lines.len(),
            self.total_bytes(),
            self.cancelled(),
            self.elapsed.as_secs_f64(),
        ));

        text.join("\n")
    }

    /// Ширина колонки адресов — по самому длинному адресу.
    fn width(&self) -> usize {
        self.lines
            .iter()
            .map(|line| line.url.len())
            .max()
            .unwrap_or(0)
    }
}

impl Line {
    /// Строка отчёта: адрес, дополненный пробелами до `width`, результат и время.
    fn text(&self, width: usize) -> String {
        let verdict = match &self.outcome {
            Outcome::Downloaded { bytes } => format!("ок, {bytes} байт"),
            Outcome::Failed(Failure::Status(code)) => format!("код состояния {code}"),
            Outcome::Failed(Failure::Transport(message)) => format!("сбой: {message}"),
            Outcome::TimedOut => "таймаут".to_string(),
            Outcome::Cancelled => "отменено".to_string(),
        };

        format!(
            "{:<width$}  {:<18}  {:.2} с",
            self.url,
            verdict,
            self.elapsed.as_secs_f64()
        )
    }
}
