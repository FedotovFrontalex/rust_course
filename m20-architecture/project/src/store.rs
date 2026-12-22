//! Хранилище задач: типаж у потребителя, реализация в памяти (уроки 17.2 и 20.5).

use crate::errors::ServiceError;

#[derive(Debug, PartialEq)]
pub struct Task {
    pub id: u64,
    pub title: String,
}

/// Граница хранения: домен ничего не знает о реализациях.
pub trait TaskStore {
    fn create(&mut self, title: &str) -> Result<Task, ServiceError>;
    fn list(&self) -> Vec<&Task>;
    fn delete(&mut self, id: u64) -> Result<(), ServiceError>;
}

/// Хранилище в памяти — как в проекте Модуля 17.
pub struct InMemoryStore {
    next_id: u64,
    tasks: Vec<Task>,
}

impl InMemoryStore {
    pub fn new() -> Self {
        InMemoryStore {
            next_id: 1,
            tasks: Vec::new(),
        }
    }
}

impl Default for InMemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskStore for InMemoryStore {
    fn create(&mut self, title: &str) -> Result<Task, ServiceError> {
        if title.trim().is_empty() {
            return Err(ServiceError::BadRequest {
                reason: String::from("текст пуст"),
            });
        }
        let task = Task {
            id: self.next_id,
            title: String::from(title),
        };
        self.next_id += 1;
        self.tasks.push(task.clone());
        Ok(task)
    }

    fn list(&self) -> Vec<&Task> {
        self.tasks.iter().collect()
    }

    fn delete(&mut self, id: u64) -> Result<(), ServiceError> {
        let length = self.tasks.len();
        self.tasks.retain(|task| task.id != id);
        if self.tasks.len() == length {
            return Err(ServiceError::NotFound { id });
        }
        Ok(())
    }
}
