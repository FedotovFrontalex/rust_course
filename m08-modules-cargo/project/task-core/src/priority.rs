//! Приоритет задачи: перечисление, название и разбор из текста.

use crate::error::ManagerError;

/// Приоритет задачи: от низкого к высокому.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// Низкий.
    Low,
    /// Обычный.
    Medium,
    /// Высокий.
    High,
}

impl Priority {
    /// Название для печати и для файла.
    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "низкий",
            Priority::Medium => "обычный",
            Priority::High => "высокий",
        }
    }
}

impl TryFrom<&str> for Priority {
    type Error = ManagerError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        match text.trim().to_lowercase().as_str() {
            "низкий" => Ok(Priority::Low),
            "обычный" => Ok(Priority::Medium),
            "высокий" => Ok(Priority::High),
            _ => Err(ManagerError::UnknownPriority(String::from(text.trim()))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_is_parsed_from_text() {
        let high = Priority::try_from("Высокий").expect("разбирается");
        assert_eq!(high, Priority::High);
        let medium = Priority::try_from(" обычный ").expect("разбирается");
        assert_eq!(medium, Priority::Medium);
        let broken = Priority::try_from("срочно");
        assert!(matches!(broken, Err(ManagerError::UnknownPriority(_))));
    }

    #[test]
    fn labels_match_the_file_format() {
        assert_eq!(Priority::Low.label(), "низкий");
        assert_eq!(Priority::Medium.label(), "обычный");
        assert_eq!(Priority::High.label(), "высокий");
    }
}
