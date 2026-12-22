//! Маршрутизатор CRUD: обработчики с состоянием-хранилищем.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::model::{NewTask, Task, TaskError};
use crate::store::TaskStore;

/// Маршрутизатор CRUD над хранилищем.
pub fn build_router<S: TaskStore + 'static>(store: Arc<S>) -> Router {
    Router::new()
        .route("/tasks", get(list).post(create))
        .route(
            "/tasks/{task_id}",
            get(show).patch(mark_done).delete(remove),
        )
        .with_state(store)
}

async fn list<S: TaskStore>(
    State(store): State<Arc<S>>,
) -> Json<Vec<Task>> {
    Json(store.list())
}

async fn show<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(store.get(task_id)?))
}

async fn create<S: TaskStore>(
    State(store): State<Arc<S>>,
    Json(new): Json<NewTask>,
) -> Result<(StatusCode, Json<Task>), TaskError> {
    let task = store.create(new.title)?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn mark_done<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<Json<Task>, TaskError> {
    Ok(Json(store.mark_done(task_id)?))
}

async fn remove<S: TaskStore>(
    State(store): State<Arc<S>>,
    Path(task_id): Path<u32>,
) -> Result<StatusCode, TaskError> {
    store.delete(task_id)?;
    Ok(StatusCode::NO_CONTENT)
}
