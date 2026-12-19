# Agent Rules

## Git
- Do not run `git commit` or `git push` yourself. Leave changes in the working tree – the user will review and commit them.

## Project Description
Rust backend (edition 2024, MSRV in `[workspace.package]`) – REST API + simple GUI (HTMX, askama templates) for users and employees. Cargo workspace:
- `.` (crate `main`) – `src/main.rs` starts the application; `src/` also contains integration tests (`*_tests.rs`, `commons_for_tests.rs`, `test_data.rs`).
- `dao/` – data access layer (diesel + SQLite, r2d2, migrations from the `migrations/` directory).
- `rest/` – actix-web endpoints (`user`, `employee`, `session`, `gui`), askama templates.

## Commands
- Build: `cargo build --workspace`
- Tests: `cargo test --workspace` (tests use an `:memory:` database and a global `MUTEX`, so they run serially)
- Lint: `cargo clippy --workspace --all-targets` – target is 0 warnings
- Format: `cargo fmt` only on files you change (do not reformat the whole repo unless asked)

## Code Conventions
- Declare shared dependencies in `[workspace.dependencies]` and use `x.workspace = true`.
- Do not use `extern crate` or `#[macro_use]`; import macros explicitly (`use log::info;`).
- Lazily initialized statics: `std::sync::LazyLock` (not `lazy_static`).
- Prefer modern idioms: let chains, `is_some_and`, `unwrap_or_default`, inline format args (`{id}`), `#[expect]` instead of `#[allow]`.
- Do not add obvious comments; comment only what needs explanation.
- Write comments and identifier names (variables, functions, types) in English whenever possible; use other languages only in justified cases (e.g. domain terms with no good English equivalent, user-facing text).
- Keep changes surgical – no unrelated refactoring.

## Tests
- Add new integration tests in `src/*_tests.rs` and start them with `setup_test!("test_name");` (sets up the database and cleanup).
- Keep DAO tests in `#[cfg(test)]` modules in `dao/src/*_dao.rs` (helpers in `dao/src/common_for_tests.rs`).
- After changing code, run `cargo test --workspace` and `cargo clippy --workspace --all-targets`.

## Database and Configuration
- Schema changes only via new migrations in `migrations/` (with `down.sql`), then update `dao/src/schema.rs` and `models.rs`.
- Configuration via environment variables / `.env`: `DATABASE_URL`, `POOL_SIZE`. Logging: `log4rs.yml`.
- Do not commit secrets, `.env` files, or local `*.sqlite3` databases.

## Security
- Endpoints that modify data must be protected by the session guard (`LoggedGuard` in `rest/src/session.rs`); when adding an endpoint, update `src/test_data.rs` (URL list checked by the access control test).
- Do not log passwords or secret values.
