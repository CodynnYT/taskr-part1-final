# taskr: Part 1 (Final)

A beginner-friendly task manager REST API built with **Rust** and **[Axum](https://github.com/tokio-rs/axum)**. This is the finished code from **Part 1** of the Axum tutorial series: a complete CRUD API, organized into a clean module structure, with all data held in memory.

> ➡️ **Next:** Part 2 adds Postgres, authentication, cookies, and deployment.

---

## What this project covers

- Setting up a Rust project and running an Axum server
- Routing: one URL, several HTTP methods
- Handlers and responses
- Extractors: reading values from the URL (`Path`), the body (`Json`), and shared state (`State`)
- JSON in and out with Serde
- Shared application state with `Arc<Mutex<...>>`
- Full CRUD: create, list, fetch one, update, delete
- Splitting a single file into modules

## Prerequisites

- [Rust](https://rustup.rs/) (stable). Built and tested with Rust 1.89.

## Run it

```bash
cargo run
```

The server starts on **http://localhost:3000**.

## Important to know

- **Data is stored in memory.** Stop the server and every change is lost. The app starts with three seed tasks each time. Part 2 replaces this with Postgres.
- **There is no input validation yet.** An empty title is accepted. Part 2 fixes that.
- **There is no authentication.** Anyone who can reach the server can read and change every task.

## API

| Method | Path | Body | Description | Success |
|--------|------|------|-------------|---------|
| `GET` | `/health` | | Health check, returns `ok` | `200` |
| `GET` | `/tasks` | | List all tasks | `200` |
| `POST` | `/tasks` | `{"title": "..."}` | Create a task | `201` |
| `GET` | `/tasks/{id}` | | Fetch one task | `200` |
| `PATCH` | `/tasks/{id}` | `{"title"?: "...", "done"?: true}` | Partial update. Send only the fields you want to change | `200` |
| `DELETE` | `/tasks/{id}` | | Delete a task | `204` |

A task that doesn't exist returns `404`. A non-numeric id (such as `/tasks/banana`) returns `400`.

A task looks like this:

```json
{ "id": 1, "title": "Learn Axum", "done": true }
```

### Try it with curl

```bash
# List the seeded tasks
curl http://localhost:3000/tasks

# Create one
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "ship part two"}'

# Mark task 4 as done (only the field you send changes)
curl -X PATCH http://localhost:3000/tasks/4 \
  -H "Content-Type: application/json" \
  -d '{"done": true}'

# Delete task 1
curl -X DELETE http://localhost:3000/tasks/1
```

If you use **RustRover** or another JetBrains IDE, open `requests.http` and run the requests with the built-in HTTP Client.

## Project structure

```
taskr/
├── Cargo.toml
├── requests.http          # Ready-to-run requests for the IDE HTTP Client
└── src/
    ├── main.rs            # Starts the server
    ├── routes.rs          # The URL map
    ├── state.rs           # Shared application state
    ├── models.rs          # Task and request types
    └── handlers/
        ├── mod.rs
        └── tasks.rs       # One handler per endpoint
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `axum` 0.8 | Web framework: routing, extractors, responses |
| `tokio` 1 | Async runtime |
| `serde` 1 | Converting structs to and from JSON |

## Continue the series

**Part 2** takes this same project further: a proper layered architecture, a real Postgres database in Docker, validation, logging, CORS, user accounts, cookie-based login, and a live deployment. Start there with the code from this repo as your starting point.
