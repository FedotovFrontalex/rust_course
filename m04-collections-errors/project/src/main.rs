//! Записная книжка: заметки по именам в консоли.
//!
//! Заметки хранятся в `HashMap` по именам. Программа читает команды,
//! разбирает их на границе программы — с проверкой каждой ошибки ввода —
//! и выполняет. Никакой ввод пользователя не приводит к панике.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

/// Книжка: имя заметки — её текст.
struct Notebook {
    notes: HashMap<String, String>,
}

impl Notebook {
    /// Создаёт пустую книжку.
    fn new() -> Self {
        Notebook {
            notes: HashMap::new(),
        }
    }

    /// Число заметок.
    fn len(&self) -> usize {
        self.notes.len()
    }

    /// Добавляет заметку. Отказывает, если имя пустое, содержит знак `;`
    /// или такая заметка уже есть.
    fn add(&mut self, name: String, note: String) -> Result<(), String> {
        if name.is_empty() {
            return Err(String::from("имя заметки не может быть пустым"));
        }
        if name.contains(';') {
            return Err(String::from("имя заметки не может содержать знак ;"));
        }
        if self.notes.contains_key(&name) {
            return Err(format!("заметка «{}» уже есть", name));
        }
        self.notes.insert(name, note);
        Ok(())
    }

    /// Текст заметки по имени.
    fn find(&self, name: &str) -> Option<&str> {
        match self.notes.get(name) {
            Some(note) => Some(note.as_str()),
            None => None,
        }
    }

    /// Удаляет заметку. Возвращает `false`, если её не было.
    fn remove(&mut self, name: &str) -> bool {
        self.notes.remove(name).is_some()
    }

    /// Имена заметок по алфавиту.
    fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for name in self.notes.keys() {
            names.push(name.as_str());
        }
        names.sort();
        names
    }

    /// Печатает все заметки.
    fn print_all(&self) {
        let names = self.names();
        if names.is_empty() {
            println!("Записная книжка пуста.");
            return;
        }
        for name in names {
            if let Some(note) = self.notes.get(name) {
                println!("{} — {}", name, note);
            }
        }
    }

    /// Записывает книжку в файл: по строке «имя;текст» на заметку.
    fn save(&self, path: &str) -> Result<(), String> {
        let mut lines = Vec::new();
        for name in self.names() {
            if let Some(note) = self.notes.get(name) {
                lines.push(format!("{};{}", name, note));
            }
        }
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        fs::write(path, text).map_err(|error| format!("{:?}", error.kind()))
    }

    /// Читает книжку из файла. Ошибка в любой строке — отказ целиком.
    fn load(path: &str) -> Result<Self, String> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => return Err(format!("{:?}", error.kind())),
        };
        let mut notebook = Notebook::new();
        let mut number = 1;
        for line in text.lines() {
            if line.is_empty() {
                number += 1;
                continue;
            }
            let Some((name, note)) = line.split_once(';') else {
                return Err(format!("строка {}: нет знака ;", number));
            };
            notebook
                .add(String::from(name), String::from(note))
                .map_err(|message| format!("строка {}: {}", number, message))?;
            number += 1;
        }
        Ok(notebook)
    }
}

/// Что пользователь попросил сделать.
#[derive(Debug, PartialEq)]
enum Command {
    Add { name: String, note: String },
    Find(String),
    Remove(String),
    List,
    Save(String),
    Load(String),
    Help,
    Quit,
}

/// Достаёт обязательный аргумент команды.
fn required_argument(text: &str, what: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        Err(format!("укажите {}", what))
    } else {
        Ok(String::from(text))
    }
}

/// Разбирает строку ввода в команду. Любая неверная строка — отказ
/// с объяснением, а не паника.
fn parse_command(line: &str) -> Result<Command, String> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    match word {
        "справка" => Ok(Command::Help),
        "список" => Ok(Command::List),
        "выход" => Ok(Command::Quit),
        "добавить" => {
            let Some((name, note)) = rest.trim().split_once(' ') else {
                return Err(String::from("нужно имя и текст: добавить <имя> <текст>"));
            };
            Ok(Command::Add {
                name: String::from(name.trim()),
                note: String::from(note.trim()),
            })
        }
        "найти" => Ok(Command::Find(required_argument(rest, "имя заметки")?)),
        "удалить" => Ok(Command::Remove(required_argument(rest, "имя заметки")?)),
        "сохранить" => Ok(Command::Save(required_argument(rest, "имя файла")?)),
        "загрузить" => Ok(Command::Load(required_argument(rest, "имя файла")?)),
        _ => Err(format!("неизвестная команда «{}»", word)),
    }
}

/// Печатает список команд.
fn print_help() {
    println!("Команды:");
    println!("  справка                  — эта подсказка");
    println!("  добавить <имя> <текст>   — новая заметка");
    println!("  найти <имя>              — показать заметку");
    println!("  удалить <имя>            — удалить заметку");
    println!("  список                   — все заметки по именам");
    println!("  сохранить <файл>         — записать книжку в файл");
    println!("  загрузить <файл>         — прочитать книжку из файла");
    println!("  выход                    — закончить работу");
}

fn main() -> ExitCode {
    let mut notebook = Notebook::new();
    println!("Записная книжка. Наберите «справка», чтобы увидеть команды.");
    loop {
        print!("книжка> ");
        io::stdout().flush().expect("не удалось вывести приглашение");
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line).expect("не удалось прочитать ввод");
        if read == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        let command = match parse_command(&line) {
            Ok(command) => command,
            Err(message) => {
                println!("Ошибка: {}.", message);
                continue;
            }
        };
        match command {
            Command::Add { name, note } => match notebook.add(name, note) {
                Ok(()) => println!("Заметка добавлена."),
                Err(message) => println!("Ошибка: {}.", message),
            },
            Command::Find(name) => match notebook.find(&name) {
                Some(note) => println!("{} — {}", name, note),
                None => println!("Заметки «{}» нет.", name),
            },
            Command::Remove(name) => {
                if notebook.remove(&name) {
                    println!("Заметка удалена.");
                } else {
                    println!("Заметки «{}» нет.", name);
                }
            }
            Command::List => notebook.print_all(),
            Command::Save(path) => match notebook.save(&path) {
                Ok(()) => println!("Сохранено заметок: {}.", notebook.len()),
                Err(message) => println!("Не удалось сохранить: {}.", message),
            },
            Command::Load(path) => match Notebook::load(&path) {
                Ok(loaded) => {
                    notebook = loaded;
                    println!("Загружено заметок: {}.", notebook.len());
                }
                Err(message) => println!("Не удалось загрузить: {}.", message),
            },
            Command::Help => print_help(),
            Command::Quit => break,
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_rejects_duplicates() {
        let mut notebook = Notebook::new();
        notebook
            .add(String::from("Анна"), String::from("Встреча в пятницу"))
            .expect("первая заметка добавляется");
        let second = notebook.add(String::from("Анна"), String::from("Другой текст"));
        assert!(second.is_err());
        assert_eq!(notebook.find("Анна"), Some("Встреча в пятницу"));
    }

    #[test]
    fn add_rejects_bad_names() {
        let mut notebook = Notebook::new();
        assert!(notebook.add(String::new(), String::from("текст")).is_err());
        assert!(
            notebook
                .add(String::from("а;б"), String::from("текст"))
                .is_err()
        );
        assert_eq!(notebook.len(), 0);
    }

    #[test]
    fn remove_reports_absence() {
        let mut notebook = Notebook::new();
        assert!(!notebook.remove("Анна"));
        notebook
            .add(String::from("Анна"), String::from("Встреча в пятницу"))
            .expect("заметка добавляется");
        assert!(notebook.remove("Анна"));
        assert_eq!(notebook.find("Анна"), None);
    }

    #[test]
    fn names_are_sorted() {
        let mut notebook = Notebook::new();
        for (name, note) in [("Вера", "один"), ("Анна", "два"), ("Борис", "три")] {
            notebook
                .add(String::from(name), String::from(note))
                .expect("заметка добавляется");
        }
        assert_eq!(notebook.names(), ["Анна", "Борис", "Вера"]);
    }

    #[test]
    fn parse_command_reports_bad_input() {
        assert_eq!(
            parse_command("лететь").unwrap_err(),
            String::from("неизвестная команда «лететь»")
        );
        assert_eq!(
            parse_command("найти").unwrap_err(),
            String::from("укажите имя заметки")
        );
        assert!(parse_command("добавить Анна").is_err());
    }

    #[test]
    fn parse_command_reads_add() {
        let command =
            parse_command("  добавить  Анна  Встреча в пятницу ").expect("команда разбирается");
        assert_eq!(
            command,
            Command::Add {
                name: String::from("Анна"),
                note: String::from("Встреча в пятницу")
            }
        );
    }

    #[test]
    fn save_and_load_keep_notes() {
        let mut notebook = Notebook::new();
        notebook
            .add(String::from("Анна"), String::from("Встреча; в пятницу"))
            .expect("заметка добавляется");
        let path = std::env::temp_dir().join("rust-course-m04-notebook.txt");
        let path = path.to_str().expect("путь — корректный UTF-8");
        notebook.save(path).expect("книжка сохраняется");
        let loaded = Notebook::load(path).expect("книжка загружается");
        std::fs::remove_file(path).expect("временный файл удаляется");
        assert_eq!(loaded.names(), ["Анна"]);
        assert_eq!(loaded.find("Анна"), Some("Встреча; в пятницу"));
    }
}
