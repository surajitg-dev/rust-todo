mod handlers;

use std::sync::Arc;
use axum::{routing::{delete, get, patch, post}, Router};
use crate::feature::todo::{business::TodoService, repository::{TodoCommandRepository, TodoQueryRepository}};

pub fn router<Q, C>(queries: Arc<Q>, commands: Arc<C>) -> Router
where
    Q: TodoQueryRepository + 'static,
    C: TodoCommandRepository + 'static,
{
    let service = Arc::new(TodoService::new(queries, commands));
    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/lists", get(handlers::list_names).post(handlers::create_list))
        .route("/api/lists/:name/todos", get(handlers::todos).post(handlers::add_todo))
        .route("/api/lists/:name/todos/:index", patch(handlers::set_completed).delete(handlers::delete_todo))
        .with_state(service)
}
