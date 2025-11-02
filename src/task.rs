use std::time::SystemTime;

pub struct Task {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) status: TaskStatus,
    pub(crate) created_on: SystemTime,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Complete(SystemTime),
    Active,
}

impl Task {
    pub fn new(id: u64, title: &str) -> Self {
        Self {
            id,
            title: String::from(title),
            status: TaskStatus::Active,
            created_on: SystemTime::now(),
        }
    }

    pub fn mark_complete(&mut self) {
        self.status = TaskStatus::Complete(SystemTime::now());
    }
}
