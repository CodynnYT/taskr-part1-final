// `crate` means the root of this project. crate::models::Task reads as
// "the Task type, from the models module, in this crate."
use crate::models::Task;

// Arc = Atomically Reference Counted. It lets many owners share ONE value
// safely. Remember ownership from chapter two? Arc is the escape hatch for
// "several places genuinely need this same thing."
// Mutex = mutual exclusion. Only one task may modify the data at a time;
// everyone else waits their turn. Together, Arc<Mutex<T>> is the standard way
// to share mutable data across concurrent requests.
use std::sync::{Arc, Mutex};

// Everything the whole app shares. Clone is required, because Axum clones the
// state for every request. That's cheap here: cloning an Arc just bumps a
// counter, and the actual data isn't copied.
#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,   // Vec<Task> is our growable task list.
    pub next_id: Arc<Mutex<u32>>,       // The counter for assigning new ids.
}

impl AppState {
    // `impl` attaches functions to a type. This one is a constructor by
    // convention, not by language rule: Rust has no special `new` keyword.
    pub fn new() -> Self {
        // Our seed tasks from chapter six move in here, and this time they
        // actually persist, because the state is built ONCE at startup
        // instead of once per request.
        let seed = vec![
            Task { id: 1, title: "Learn Axum".to_string(), done: true },
            Task { id: 2, title: "Write the script".to_string(), done: false },
            Task { id: 3, title: "Record the video".to_string(), done: false },
        ];

        Self {
            tasks: Arc::new(Mutex::new(seed)),
            // Our seeds used 1, 2, 3, so the next new task gets 4.
            next_id: Arc::new(Mutex::new(4)),
        }
    }
}
