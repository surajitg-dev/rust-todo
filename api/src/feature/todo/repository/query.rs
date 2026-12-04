use async_trait::async_trait;
use crate::feature::todo::domain::Todo;

/// CQRS read-side operations for todo lists and items.
#[async_trait]
pub trait TodoQueryRepository: Send + Sync {
    async fn list_names(&self) -> Result<Vec<String>, String>;
    async fn todos(&self, name: &str) -> Result<Vec<Todo>, String>;
}
