use std::sync::Arc;
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Deserialize;
use crate::feature::todo::{business::TodoService, domain::{Todo, TodoError}};

type AppState = Arc<TodoService>;

#[derive(Deserialize)]
pub struct CreateListRequest { name: String }
#[derive(Deserialize)]
pub struct CreateTodoRequest { task: String }
#[derive(Deserialize)]
pub struct SetCompletedRequest { completed: bool }

pub async fn health() -> &'static str { "ok" }

pub async fn list_names(State(service): State<AppState>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(service.list_names().await?))
}

pub async fn create_list(State(service): State<AppState>, Json(body): Json<CreateListRequest>) -> Result<StatusCode, ApiError> {
    service.create_list(body.name).await?;
    Ok(StatusCode::CREATED)
}

pub async fn todos(State(service): State<AppState>, Path(name): Path<String>) -> Result<Json<Vec<Todo>>, ApiError> {
    Ok(Json(service.todos(&name).await?))
}

pub async fn add_todo(State(service): State<AppState>, Path(name): Path<String>, Json(body): Json<CreateTodoRequest>) -> Result<(StatusCode, Json<Todo>), ApiError> {
    Ok((StatusCode::CREATED, Json(service.add(&name, body.task).await?)))
}

pub async fn set_completed(State(service): State<AppState>, Path((name, index)): Path<(String, usize)>, Json(body): Json<SetCompletedRequest>) -> Result<Json<Todo>, ApiError> {
    Ok(Json(service.set_completed(&name, index, body.completed).await?))
}

pub async fn delete_todo(State(service): State<AppState>, Path((name, index)): Path<(String, usize)>) -> Result<StatusCode, ApiError> {
    service.delete(&name, index).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub struct ApiError(TodoError);
impl From<TodoError> for ApiError { fn from(error: TodoError) -> Self { Self(error) } }
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            TodoError::Invalid(_) => StatusCode::BAD_REQUEST,
            TodoError::NotFound => StatusCode::NOT_FOUND,
            TodoError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, self.0.to_string()).into_response()
    }
}
