use crate::task::*;
use std::collections::HashMap;

pub struct TaskManager {
    store: HashMap<u64, Task>,
}

#[derive(Debug, PartialEq)]
pub enum TaskError {
    Missing,
    AlraedyCompleted,
}

impl TaskManager {
    pub fn new() -> Self {
        TaskManager {
            store: HashMap::new(),
        }
    }

    pub fn new_task(&mut self, name: &str) -> u64 {
        let task_id = (self.store.len() + 1) as u64;
        self.store.insert(task_id, Task::new(task_id, name));
        task_id
    }

    pub fn finish(&mut self, id: u64) -> Result<(), TaskError> {
        let t = self.store.get_mut(&id).ok_or(TaskError::Missing)?;
        t.mark_complete();
        Ok(())
    }

    pub fn get_task(&self, id: u64) -> Result<(String, TaskStatus), TaskError> {
        self.store
            .get(&id)
            .ok_or(TaskError::Missing)
            .map(|t| (t.title.clone(), t.status.clone()))
    }

    pub fn complete_tasks(&self) -> Vec<(u64, String)> {
        self.store
            .iter()
            .map(|(k, v)| v)
            .filter_map(|t| match t.status {
                TaskStatus::Active => None,
                TaskStatus::Complete(_) => Some((t.id, t.title.clone())),
            })
            .collect()
    }

    pub fn active_tasks(&self) -> Vec<(u64, String)> {
        self.store
            .iter()
            .map(|(k, v)| v)
            .filter_map(|t| match t.status {
                TaskStatus::Complete(_) => None,
                TaskStatus::Active => Some((t.id, t.title.clone())),
            })
            .collect()
    }

    pub fn task_count(&self) -> usize {
        self.store.len()
    }
}
