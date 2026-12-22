//! Ошибки менеджера задач.

use std::error::Error;
use std::fmt;

/// Всё, что может пойти не так в менеджере.
#[derive(Debug)]
pub enum ManagerError {
    /// Название задачи пустое.
    EmptyTitle,
    /// В названии есть знак `;` — он разделитель в файле.
    TitleWithSemicolon,
    /// Неизвестный приоритет.
    UnknownPriority(String),
    /// Задачи с таким номером нет.
    NotFound(u32),
    /// В строке файла нет знака `;`.
    BadLine {
        /// Номер строки.
        line: usize,
    },
    /// Ошибка ввода-вывода при работе с файлом.
    Io(std::io::Error),
}

impl fmt::Display for ManagerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ManagerError::EmptyTitle => write!(f, "название задачи не может быть пустым"),
            ManagerError::TitleWithSemicolon => {
                write!(f, "название не может содержать знак ;")
            }
            ManagerError::UnknownPriority(text) => {
                write!(f, "неизвестный приоритет: «{}»", text)
            }
            ManagerError::NotFound(id) => write!(f, "задачи с номером {} нет", id),
            ManagerError::BadLine { line } => write!(f, "в строке {} нет знака ;", line),
            ManagerError::Io(error) => write!(f, "ошибка ввода-вывода: {}", error),
        }
    }
}

impl Error for ManagerError {
    /// Причина есть только у ошибки ввода-вывода.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ManagerError::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ManagerError {
    fn from(error: std::io::Error) -> Self {
        ManagerError::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_written_in_russian() {
        let empty = ManagerError::EmptyTitle.to_string();
        assert_eq!(empty, "название задачи не может быть пустым");
        let missing = ManagerError::NotFound(7).to_string();
        assert_eq!(missing, "задачи с номером 7 нет");
        let broken = ManagerError::BadLine { line: 2 }.to_string();
        assert_eq!(broken, "в строке 2 нет знака ;");
    }
}
