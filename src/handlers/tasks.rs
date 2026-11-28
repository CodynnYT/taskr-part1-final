use axum::{
    extract::{Path, State},   // State is the extractor for shared data.
    http::StatusCode,
    Json,
};

use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

// CREATE.
// Two extractors: State gives us the shared data, Json gives us the body.
// State comes first, the body extractor comes last. That ordering rule again.
pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> (StatusCode, Json<Task>) {
    // .lock() takes the mutex. From here until the guard is dropped, we are
    // the only ones touching this data. .unwrap() because locking only fails
    // if another thread crashed while holding it.
    let mut tasks = state.tasks.lock().unwrap();
    let mut next_id = state.next_id.lock().unwrap();

    let task = Task {
        // * reads through the lock guard to the u32 underneath.
        id: *next_id,
        title: payload.title,
        done: false,
    };

    // Bump the counter for next time.
    *next_id += 1;
    // .clone() because we're storing one copy in the list and returning another.
    tasks.push(task.clone());

    (StatusCode::CREATED, Json(task))
}

// READ ALL.
// Same signature as chapter six, but the tasks come from state now instead of
// being rebuilt on every request. That one change is the whole difference
// between a demo and an application.
pub async fn list(State(state): State<AppState>) -> Json<Vec<Task>> {
    let tasks = state.tasks.lock().unwrap();
    // .clone() gives back an owned copy so the lock is released immediately.
    Json(tasks.clone())
}

// READ ONE.
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Task>, StatusCode> {
    let tasks = state.tasks.lock().unwrap();

    tasks
        .iter()
        .find(|t| t.id == id)
        .map(|t| Json(t.clone()))
        .ok_or(StatusCode::NOT_FOUND)
}

// UPDATE.
// PATCH means partial update, which is why UpdateTask used Option fields.
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();

    // iter_mut() is like iter() but hands us mutable references, so we can
    // actually change what we find.
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(StatusCode::NOT_FOUND)?; // The ? operator: if this is an Err,
                                        // return it from the whole function
                                        // right now. If it's Ok, unwrap it and
                                        // keep going. Early-return for failure,
                                        // in one character.

    // Only overwrite the fields the client actually sent.
    // `if let Some(x)` runs the block only when the Option has a value.
    if let Some(title) = payload.title {
        task.title = title;
    }
    if let Some(done) = payload.done {
        task.done = done;
    }

    Ok(Json(task.clone()))
}

// DELETE.
// Returning a bare StatusCode is fine. Axum makes a response with no body.
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> StatusCode {
    let mut tasks = state.tasks.lock().unwrap();
    let before = tasks.len();

    // .retain() keeps every element where the closure returns true, which
    // here means "keep everything that ISN'T the id we're deleting."
    tasks.retain(|t| t.id != id);

    if tasks.len() < before {
        // 204 No Content: it worked, and there's nothing to send back.
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
