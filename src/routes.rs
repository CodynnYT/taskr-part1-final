use axum::{routing::get, Router};

use crate::handlers::tasks;
use crate::state::AppState;

// The whole URL map, extracted into one function. main.rs no longer knows or
// cares what the routes are, and this file doesn't know how the server starts.
// That separation is why you can read either one on its own.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        // Collection routes: list them all, or create a new one.
        .route("/tasks", get(tasks::list).post(tasks::create))
        // Item routes: all three act on ONE task, identified by the URL.
        // patch = partial update. delete = remove.
        .route(
            "/tasks/{id}",
            get(tasks::get_one).patch(tasks::update).delete(tasks::delete),
        )
        // .with_state() hands the state to the router. Until you call this,
        // the router isn't finished. The compiler literally won't let you
        // serve it, because it knows a state is still missing.
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}
