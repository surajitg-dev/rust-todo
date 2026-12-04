use std::sync::Arc;

use crate::feature::todo::{
    domain::{Todo, TodoError},
    repository::{TodoCommandRepository, TodoQueryRepository},
};

pub struct TodoService {
    queries: Arc<dyn TodoQueryRepository>,
    commands: Arc<dyn TodoCommandRepository>,
}

impl TodoService {
    pub fn new(queries: Arc<dyn TodoQueryRepository>, commands: Arc<dyn TodoCommandRepository>) -> Self {
        Self { queries, commands }
    }

    pub async fn list_names(&self) -> Result<Vec<String>, TodoError> {
        self.queries.list_names().await.map_err(TodoError::Storage)
    }

    pub async fn create_list(&self, name: String) -> Result<(), TodoError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(TodoError::Invalid("List name cannot be empty".into()));
        }
        self.commands.create_list(name.to_owned()).await.map_err(TodoError::Storage)
    }

    pub async fn todos(&self, name: &str) -> Result<Vec<Todo>, TodoError> {
        self.queries.todos(name).await.map_err(TodoError::Storage)
    }

    pub async fn add(&self, name: &str, task: String) -> Result<Todo, TodoError> {
        if name.trim().is_empty() {
            return Err(TodoError::Invalid("List name cannot be empty".into()));
        }
        let task = task.trim();
        if task.is_empty() {
            return Err(TodoError::Invalid("Task cannot be empty".into()));
        }
        let todo = Todo::new(task.to_owned());
        self.commands.add(name, todo.clone()).await.map_err(TodoError::Storage)?;
        Ok(todo)
    }

    pub async fn set_completed(&self, name: &str, index: usize, completed: bool) -> Result<Todo, TodoError> {
        let mut todo = self.queries.todos(name).await.map_err(TodoError::Storage)?
            .get(index).cloned().ok_or(TodoError::NotFound)?;
        self.commands.set_completed(name, index, completed).await
            .map_err(TodoError::Storage)?
            .then_some(()).ok_or(TodoError::NotFound)?;
        todo.set_completed(completed);
        Ok(todo)
    }

    pub async fn delete(&self, name: &str, index: usize) -> Result<(), TodoError> {
        self.commands.delete(name, index).await.map_err(TodoError::Storage)?
            .then_some(()).ok_or(TodoError::NotFound)
    }
}
