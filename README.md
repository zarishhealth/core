# core

The ZarishHealth Rust workspace: the FHIR engine, storage, sync, auth, the HTTP
server and the `zarish` command. `zarish-server` is published as a library as well
as a binary, so the desktop application embeds the same server and a field laptop
can serve the API offline.

`CATALOGUE.md` §3.4 lists the crates and what each one is for; `BLUEPRINT.md` holds
the rules they implement.

## Build and test

```sh
rustup show                                            # pinned in rust-toolchain.toml
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```

The same checks, in the same order, run from one script:

```sh
scripts/check.sh                # every check
scripts/check.sh fmt test       # one or more named checks
```

No CI workflow is committed: validation runs on the machine that made the change,
and a check whose tool is missing is reported as skipped, never as passing.

## Run the server foundation

`zarish-server` reads its listener address from `ZARISH_BIND`. The default is
`127.0.0.1:8080`, which keeps a local development server off the network unless a
different address is configured.

```sh
ZARISH_BIND=127.0.0.1:8080 cargo run -p zarish-server --locked
```

`GET /livez` returns `204 No Content` when the process is running. `GET /readyz`
returns `503 Service Unavailable` until storage migrations and required dependencies
mark the application ready. Every response includes a generated UUIDv7 `x-request-id`.
The server exits with a configuration error when `ZARISH_BIND` is not a valid socket
address and waits for `Ctrl-C` for graceful shutdown.

Migrations are kept per backend and run with an explicit source:

```sh
sqlx migrate run --source migrations/sqlite
sqlx migrate run --source migrations/postgres
```

`.sqlx/` holds the offline query data written by `cargo sqlx prepare`; it is
committed and checked with `cargo sqlx prepare --check`, which `scripts/check.sh`
runs once the directory is no longer empty.

## Rules

- Synthetic data only. No personal or patient data in code, fixtures, logs or tests.
- No Java, and nothing JVM-based, anywhere in this repository.
- Identifiers are UUIDv7 and never derived from personal data.
- FHIR is R5, and clinical data is served only under `/fhir`.

`AGENTS.md` in this directory is the short contributor note; the workspace rules are
in `GOVERNANCE.md` at the workspace root.
