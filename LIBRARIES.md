# Libraries / Библиотеки

Versions are in `Cargo.toml`. Add a library with `cargo add <name>`, remove it with `cargo remove <name>`.

Версии записаны в `Cargo.toml`. Добавить библиотеку: `cargo add <имя>`, убрать: `cargo remove <имя>`.

## Application / Приложение

| Library | What it does | Что делает |
|---|---|---|
| `tokio` | runs `async` code | выполняет `async`-код |
| `axum` | web framework | веб-фреймворк: маршруты и обработчики |
| `serde`, `serde_json` | structures to JSON and back | структуры в JSON и обратно, как Jackson |
| `reqwest` | HTTP client; calls the model | HTTP-клиент, ходит к модели |
| `sqlx` | PostgreSQL and migrations | PostgreSQL и миграции |
| `uuid` | identifiers | идентификаторы |
| `thiserror` | less code for own error types | меньше кода для своих ошибок |
| `async-trait` | `async` methods in a trait used as `dyn` | `async`-методы в трейте, который берут как `dyn` |
| `tracing`, `tracing-subscriber` | logging | логи |
| `dotenvy` | reads `.env` | читает `.env` |

## Tests / Тесты

| Library | What it does | Что делает |
|---|---|---|
| `testcontainers-modules` | PostgreSQL in Docker for a test | PostgreSQL в Docker на время теста |
| `tempfile` | a folder removed after the test | временная папка, удаляется после теста |
| `tower`, `http-body-util` | call the web application without a network | вызывают веб-приложение без сети |
