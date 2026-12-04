# Rust Todo

A small full-stack todo application: a Next.js + React interface styled with Bootstrap, and a Rust/Axum API. The API uses a JSON file for persistence and separates the todo feature into endpoint, business, domain, repository (CQRS), and infrastructure layers.

## Requirements

- Rust stable (with Cargo)
- Node.js 20+

## Run the API

From the repository root:

```bash
cargo run -p todo-api
```

The API listens on `http://localhost:3001`. It creates `api/data/todos.json` when the first list or task is saved. Set `TODO_API_ADDR` to change the listen address, or `TODO_DB_PATH` to choose another JSON file.

## Run the web app

```bash
cd web
npm install
npm run dev
```

Open `http://localhost:3000`. To use a different API origin, set `NEXT_PUBLIC_API_URL` (for example, `http://localhost:3001`) in `web/.env.local`.

## API

- `GET /api/lists` — list names
- `POST /api/lists` — create a named list (`{"name":"Personal"}`)
- `GET /api/lists/:name/todos` — list todos
- `POST /api/lists/:name/todos` — add a task (`{"task":"Buy Apple"}`)
- `PATCH /api/lists/:name/todos/:index` — set completion (`{"completed":true}`)
- `DELETE /api/lists/:name/todos/:index` — delete a task
- `GET /health` — health check

The JSON database is an object keyed by list name; each value is an array of todos. Todos use camelCase JSON fields: `task`, `completed`, `createdOn`, and `completedOn` (null until completed). The CQRS read and write repositories are separate, and filesystem access is serialized to prevent concurrent read/modify/write updates from losing data.
