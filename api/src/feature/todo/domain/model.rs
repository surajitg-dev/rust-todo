use chrono::Local;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Todo {
    pub task: String,
    pub completed: bool,
    pub created_on: String,
    pub completed_on: Option<String>,
}

impl Todo {
    pub fn new(task: String) -> Self {
        Self {
            task,
            completed: false,
            created_on: Self::now(),
            completed_on: None,
        }
    }

    pub fn set_completed(&mut self, completed: bool) {
        self.completed = completed;
        self.completed_on = if completed { Some(Self::now()) } else { None };
    }

    fn now() -> String {
        Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
    }
}

#[derive(Debug, Error)]
pub enum TodoError {
    #[error("{0}")]
    Invalid(String),
    #[error("Todo not found")]
    NotFound,
    #[error("Storage error: {0}")]
    Storage(String),
}
