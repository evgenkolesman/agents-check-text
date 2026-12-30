# agents-check-text

A service that asks an agent to check a folder for security problems. The agent can only list and read files.

## Run

```
docker compose up -d
cp .env.example .env    # then put your model into LLM_BASE_URL and LLM_MODEL
cargo run
```

Then send the requests of `requests.http`.

- `POST /scans` `{"path": "src", "task": "..."}` checks a folder under `SCAN_ROOT`.
- `POST /scans/file` checks one file sent in the request (form fields `file` and `task`), up to 100 KB:
  `curl -F "file=@main.rs" -F "task=Check it" http://localhost:8095/scans/file`

The whole thing in Docker: `docker compose up -d --build`, port 8096. `SCAN_DIR` in `.env` is the folder it sees,
`LLM_DOCKER_BASE_URL` the model. CI/CD: `.github/workflows/ci.yml`.

## Layers

| File | What it does |
|---|---|
| `src/main.rs` | puts the parts together |
| `src/api/` | HTTP: routes, handlers, errors into statuses |
| `src/service/` | the rules: which folder or file, what task, keep the report |
| `src/agent/` | the loop with the model and its two read-only tools |
| `src/workspace/` | the only way to the files: inside the root, no secrets |
| `src/llm/` | the client of the model |
| `src/repository/` | PostgreSQL |

## Safety

- Only folders under `SCAN_ROOT`, and nothing outside them, even through a link.
- Files that may hold secrets are listed but not read.
- File contents reach the model inside a random `untrusted` tag.
- The service has no login: keep it on `127.0.0.1`.

## Tests

`cargo test`. The test of the database starts PostgreSQL in Docker.
