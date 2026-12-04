use async_trait::async_trait;
use crate::feature::todo::domain::Todo;

/// CQRS write-side operations for todo lists and items.
#[async_trait]
pub trait TodoCommandRepository: Send + Sync {
    async fn create_list(&self, name: String) -> Result<(), String>;
    async fn add(&self, name: &str, todo: Todo) -> Result<(), String>;
    async fn set_completed(&self, name: &str, index: usize, completed: bool) -> Result<bool, String>;
    async fn delete(&self, name: &str, index: usize) -> Result<bool, String>;
}
