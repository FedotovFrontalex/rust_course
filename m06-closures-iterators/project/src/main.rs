//! Анализатор журналов: разбирает записи журнала и печатает отчёт.
//!
//! Формат строки журнала: `ЧЧ:ММ:СС УРОВЕНЬ Текст сообщения`.
//! Запуск без аргументов разбирает встроенный пример,
//! запуск с аргументом — файл, имя которого передано в аргументе.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::process::ExitCode;

/// Образец журнала для запуска без аргументов.
const SAMPLE: &str = "10:15:02 INFO Сервер запущен
10:15:04 WARN Медленный ответ: 850 мс
10:15:10 INFO Пользователь вошёл
10:16:01 ERROR База данных недоступна
10:16:05 INFO Повторное подключение
11:00:00 INFO Отчёт отправлен
11:02:30 WARN Медленный ответ: 960 мс
11:02:31 ERROR База данных недоступна
11:05:00 DEBUG Кэш очищен
";

/// Уровень важности записи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    /// Все уровни — от наименее до наиболее важного.
    const ALL: [Level; 4] = [Level::Debug, Level::Info, Level::Warn, Level::Error];

    /// Имя уровня так, как оно пишется в журнале.
    fn name(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

/// Одна запись журнала.
#[derive(Debug)]
struct Entry {
    hour: u32,
    minute: u32,
    level: Level,
    message: String,
}

/// Ошибка разбора строки журнала.
#[derive(Debug)]
enum ParseError {
    MissingTime,
    MissingLevel,
    EmptyMessage,
    BadTime,
    UnknownLevel(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            ParseError::MissingTime => String::from("нет времени"),
            ParseError::MissingLevel => String::from("нет уровня"),
            ParseError::EmptyMessage => String::from("нет текста записи"),
            ParseError::BadTime => String::from("время не в формате ЧЧ:ММ:СС"),
            ParseError::UnknownLevel(level) => format!("неизвестный уровень: {}", level),
        };
        write!(f, "{}", message)
    }
}

/// Ищет уровень по имени из журнала.
fn level_from(text: &str) -> Option<Level> {
    Level::ALL.into_iter().find(|level| level.name() == text)
}

/// Разбирает время вида `ЧЧ:ММ:СС` и возвращает час и минуту.
fn parse_time(text: &str) -> Result<(u32, u32), ParseError> {
    let mut parts = text.split(':');
    let hour = parts.next().unwrap_or("");
    let minute = parts.next().unwrap_or("");
    let hour = hour.parse().map_err(|_| ParseError::BadTime)?;
    let minute = minute.parse().map_err(|_| ParseError::BadTime)?;
    Ok((hour, minute))
}

impl Entry {
    /// Разбирает одну строку журнала.
    fn parse(line: &str) -> Result<Entry, ParseError> {
        let mut parts = line.split_whitespace();
        let time = parts.next().ok_or(ParseError::MissingTime)?;
        let level = parts.next().ok_or(ParseError::MissingLevel)?;
        let message = parts.collect::<Vec<&str>>().join(" ");
        let (hour, minute) = parse_time(time)?;
        let level = level_from(level).ok_or_else(|| ParseError::UnknownLevel(level.to_string()))?;
        if message.is_empty() {
            return Err(ParseError::EmptyMessage);
        }
        Ok(Entry {
            hour,
            minute,
            level,
            message,
        })
    }
}

/// Разбирает весь журнал. Пустые строки пропускаются; при ошибке
/// возвращается номер строки и описание ошибки.
fn parse_all(text: &str) -> Result<Vec<Entry>, String> {
    let numbered = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty());
    numbered
        .map(|(index, line)| {
            Entry::parse(line)
                .map_err(|error| format!("строка {}: {}", index + 1, error))
        })
        .collect()
}

/// Считает записи по уровням.
fn count_by_level(entries: &[Entry]) -> HashMap<Level, usize> {
    entries
        .iter()
        .map(|entry| entry.level)
        .fold(HashMap::new(), |mut counts, level| {
            *counts.entry(level).or_insert(0) += 1;
            counts
        })
}

/// Находит в сообщении первое число — например, время в миллисекундах.
fn milliseconds_in(message: &str) -> Option<u32> {
    message
        .split_whitespace()
        .filter_map(|word| word.parse::<u32>().ok())
        .next()
}

/// Собирает числа из всех сообщений журнала.
fn slow_responses(entries: &[Entry]) -> Vec<u32> {
    entries
        .iter()
        .filter_map(|entry| milliseconds_in(&entry.message))
        .collect()
}

/// Проходит по журналу час за часом: каждый элемент — час и записи этого часа.
///
/// Журнал считается упорядоченным по времени.
struct HourGroups<'a> {
    entries: std::slice::Iter<'a, Entry>,
    /// Запись, прочитанная для проверки и отложенная до следующего часа.
    pending: Option<&'a Entry>,
}

impl<'a> HourGroups<'a> {
    fn new(entries: &'a [Entry]) -> Self {
        HourGroups {
            entries: entries.iter(),
            pending: None,
        }
    }

    /// Отдаёт следующую запись: сначала отложенную, потом из журнала.
    fn take_next(&mut self) -> Option<&'a Entry> {
        match self.pending.take() {
            Some(entry) => Some(entry),
            None => self.entries.next(),
        }
    }
}

impl<'a> Iterator for HourGroups<'a> {
    type Item = (u32, Vec<&'a Entry>);

    fn next(&mut self) -> Option<Self::Item> {
        let first = self.take_next()?;
        let hour = first.hour;
        let mut group = vec![first];
        while let Some(entry) = self.entries.next() {
            if entry.hour == hour {
                group.push(entry);
            } else {
                self.pending = Some(entry);
                break;
            }
        }
        Some((hour, group))
    }
}

/// Печатает отчёт по журналу.
fn run(text: &str) -> Result<(), String> {
    let entries = parse_all(text)?;
    println!("Записей: {}", entries.len());

    let counts = count_by_level(&entries);
    let by_level = Level::ALL
        .iter()
        .map(|level| {
            format!(
                "{} — {}",
                level.name(),
                counts.get(level).copied().unwrap_or(0)
            )
        })
        .collect::<Vec<String>>()
        .join(", ");
    println!("По уровням: {}", by_level);

    let first = entries.iter().next();
    let last = entries.iter().last();
    if let (Some(first), Some(last)) = (first, last) {
        println!(
            "Период: {:02}:{:02} — {:02}:{:02}",
            first.hour, first.minute, last.hour, last.minute
        );
    }

    println!("Ошибки:");
    let errors = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.level == Level::Error);
    for (index, entry) in errors {
        println!(
            "  {}. {} ({:02}:{:02})",
            index + 1,
            entry.message,
            entry.hour,
            entry.minute
        );
    }

    println!("По часам:");
    for (hour, group) in HourGroups::new(&entries) {
        let errors = group
            .iter()
            .filter(|entry| entry.level == Level::Error)
            .count();
        println!(
            "  {:02}:00 — записей {}, ошибок {}",
            hour,
            group.len(),
            errors
        );
    }

    println!("Медленные ответы:");
    let slow = slow_responses(&entries);
    match slow.iter().max() {
        Some(largest) => {
            let total: u32 = slow.iter().sum();
            let average = f64::from(total) / slow.len() as f64;
            println!(
                "  замеров {}, максимум {} мс, в среднем {:.0} мс",
                slow.len(),
                largest,
                average
            );
        }
        None => println!("  замеров нет"),
    }

    Ok(())
}

fn main() -> ExitCode {
    let path = std::env::args().nth(1);
    let text = match path {
        Some(path) => match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("Не удалось прочитать «{}»: {}", path, error);
                return ExitCode::from(1);
            }
        },
        None => String::from(SAMPLE),
    };
    match run(&text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}", message);
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> Vec<Entry> {
        parse_all(SAMPLE).expect("образец должен разбираться")
    }

    #[test]
    fn level_is_found_by_name() {
        assert_eq!(level_from("ERROR"), Some(Level::Error));
        assert_eq!(level_from("info"), None);
        assert_eq!(level_from("TRACE"), None);
    }

    #[test]
    fn entry_is_parsed() {
        let entry = Entry::parse("10:16:01 ERROR База данных недоступна")
            .expect("запись должна разбираться");
        assert_eq!(entry.hour, 10);
        assert_eq!(entry.minute, 16);
        assert_eq!(entry.level, Level::Error);
        assert_eq!(entry.message, "База данных недоступна");
    }

    #[test]
    fn bad_lines_are_rejected() {
        assert!(matches!(
            Entry::parse("INFO только уровень"),
            Err(ParseError::BadTime)
        ));
        assert!(matches!(Entry::parse("10:00:00"), Err(ParseError::MissingLevel)));
        assert!(matches!(
            Entry::parse("10:00:00 TRACE текст"),
            Err(ParseError::UnknownLevel(_))
        ));
        assert!(matches!(Entry::parse("10:00:00 WARN"), Err(ParseError::EmptyMessage)));
    }

    #[test]
    fn parse_all_reports_line_number() {
        let error = parse_all("10:00:00 INFO кот\nплохая строка").unwrap_err();
        assert_eq!(error, "строка 2: время не в формате ЧЧ:ММ:СС");
        assert!(matches!(Entry::parse("   "), Err(ParseError::MissingTime)));
    }

    #[test]
    fn parse_all_skips_blank_lines() {
        let entries = parse_all("\n10:00:00 INFO кот\n\n").expect("журнал должен разбираться");
        assert_eq!(entries.len(), 1);
        assert_eq!(sample_entries().len(), 9);
    }

    #[test]
    fn counts_and_milliseconds_come_from_entries() {
        let entries = sample_entries();
        let counts = count_by_level(&entries);
        assert_eq!(counts.get(&Level::Error), Some(&2));
        assert_eq!(counts.get(&Level::Info), Some(&4));
        assert_eq!(slow_responses(&entries), vec![850, 960]);
    }

    #[test]
    fn hour_groups_split_entries_by_hour() {
        let entries = sample_entries();
        let sizes: Vec<(u32, usize)> = HourGroups::new(&entries)
            .map(|(hour, group)| (hour, group.len()))
            .collect();
        assert_eq!(sizes, vec![(10, 5), (11, 4)]);
        assert!(HourGroups::new(&[]).next().is_none());
    }
}
