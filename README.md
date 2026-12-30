# agents-check-text

A service that asks an agent to check a folder for security problems. The agent can only list and read files.

## Run

```
docker compose up -d
cp .env.example .env    # then put your model into LLM_BASE_URL and LLM_MODEL
cargo run
```

Then send the requests of `requests.http`.

## Layers

| File | What it does |
|---|---|
| `src/main.rs` | puts the parts together |
| `src/api.rs` | HTTP: routes, JSON, errors into statuses |
| `src/service.rs` | the rules: which folder, what task, keep the report |
| `src/agent.rs` | the loop with the model and its two read-only tools |
| `src/workspace.rs` | the only way to the files: inside the root, no secrets |
| `src/llm.rs` | the client of the model |
| `src/repository.rs` | PostgreSQL |

## Safety

- Only folders under `SCAN_ROOT`, and nothing outside them, even through a link.
- Files that may hold secrets are listed but not read.
- File contents reach the model inside a random `untrusted` tag.
- The service has no login: keep it on `127.0.0.1`.

## Tests

`cargo test`. The test of the database starts PostgreSQL in Docker.
