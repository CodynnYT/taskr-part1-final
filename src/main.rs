// Every module has to be declared at the crate root, or Rust won't compile
// the file at all. These five lines are what turn our folders into modules.
mod handlers;
mod models;
mod routes;
mod state;

use state::AppState;

#[tokio::main]
async fn main() {
    // Build the state once, at startup. This is the moment that fixes the
    // amnesia: one AppState, alive for the life of the process, shared by
    // every request that arrives.
    let state = AppState::new();

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("taskr running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
