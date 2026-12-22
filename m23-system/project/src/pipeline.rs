//! Модель конвейера: стадии и связи между ними.

use crate::parser::ParseError;

/// Одна стадия конвейера: имя программы и аргументы.
#[derive(Debug, PartialEq)]
pub struct Stage {
    pub program: String,
    pub args: Vec<String>,
}

/// Конвейер: вход первой стадии — stdin, выход — stdout последней.
#[derive(Debug, PartialEq)]
pub struct Pipeline {
    pub stages: Vec<Stage>,
}

impl Pipeline {
    /// Сборка из разобранных строк.
    pub fn from_args(stages: Vec<Vec<String>>) -> Result<Pipeline, ParseError> {
        if stages.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        let built: Vec<Stage> = stages
            .into_iter()
            .filter_map(|mut args| {
                let program = if args.is_empty() {
                    return None;
                } else {
                    args.remove(0)
                };
                Some(Stage { program, args })
            })
            .collect();
        if built.is_empty() {
            return Err(ParseError::EmptyStage);
        }
        Ok(Pipeline { stages: built })
    }

    /// Сколько связей-каналов между стадиями (уроки 23.2 и 23.5).
    pub fn connections(&self) -> usize {
        self.stages.len().saturating_sub(1)
    }
}

#[cfg(test)]
#[path = "../tests/pipeline_tests.rs"]
mod tests;
