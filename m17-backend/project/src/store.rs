//! Хранилище задач в памяти и типаж для подмены в тестах.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::model::Task;
use crate::model::TaskError;

/// Граница хранилища: типаж без HTTP для подмены в тестах.
pub trait TaskStore: Send + Sync {
    /// Возвращает все задачи.
    fn list(&self) -> Vec<Task>;
    /// Возвращает задачу по номеру.
    fn get(&self, id: u32) -> Result<Task, TaskError>;
    /// Создаёт задачу и возвращает её.
    fn create(&self, title: String) -> Result<Task, TaskError>;
    /// Отмечает задачу выполненной.
    fn mark_done(&self, id: u32) -> Result<Task, TaskError>;
    /// Удаляет задачу.
    fn delete(&self, id: u32) -> Result<(), TaskError>;
}

/// Хранилище задач в памяти под мьютексом.
#[derive(Default)]
pub struct MemoryStore {
    tasks: Mutex<HashMap<u32, Task>>,
    next_id: Mutex<u32>,
}

impl TaskStore for MemoryStore {
    fn list(&self) -> Vec<Task> {
        let tasks = self.tasks.lock().expect("мьютекс свободен");
        let mut sorted: Vec<Task> = tasks.values().cloned().collect();
        sorted.sort_by_key(|task| task.id);
        sorted
    }

    fn get(&self, id: u32) -> Result<Task, TaskError> {
        let tasks = self.tasks.lock().expect("мьютекс свободен");
        tasks.get(&id).cloned().ok_or(TaskError::NotFound(id))
    }

    fn create(&self, title: String) -> Result<Task, TaskError> {
        if title.trim().is_empty() {
            return Err(TaskError::Empty);
        }
        let mut next_id = self.next_id.lock().expect("мьютекс свободен");
        *next_id += 1;
        let id = *next_id;
        drop(next_id);

        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        let task = Task {
            id,
            title,
            done: false,
        };
        tasks.insert(id, task.clone());
        Ok(task)
    }

    fn mark_done(&self, id: u32) -> Result<Task, TaskError> {
        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        let task = tasks.get_mut(&id).ok_or(TaskError::NotFound(id))?;
        task.done = true;
        Ok(task.clone())
    }

    fn delete(&self, id: u32) -> Result<(), TaskError> {
        let mut tasks = self.tasks.lock().expect("мьютекс свободен");
        tasks.remove(&id).ok_or(TaskError::NotFound(id))?;
        Ok(())
    }
}
