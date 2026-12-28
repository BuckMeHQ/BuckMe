# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

BuckMe is a Rust (edition 2024) Cargo workspace monorepo. Members are globbed in the root `Cargo.toml`: `src/channels/*`, `src/crates/*`, `src/services/*`. Shared dependency versions live in `[workspace.dependencies]`; member crates use `{ workspace = true }`. The root has no package of its own.

- `src/services/customer` (`buckme-customer`): Postgres + RabbitMQ service exposing HTTP and gRPC.
- `src/channels/web` (`web-channel`): Topcoat (server-rendered) web UI backed by SQLite via `rusqlite`.
- `src/crates/{common,contracts,messaging,proto}`: shared libs (tracing/retry/shutdown helpers, event and API contracts, RabbitMQ wrapper, tonic/prost codegen from `proto/customer.proto`).

The two halves are independent: `web-channel` does not call the customer service, and it has its own SQLite schema and domain model.

## Commands

Run from the repo root unless noted. `.cargo/config.toml` sets `SQLX_OFFLINE=true`, so sqlx macros compile from the checked-in `.sqlx/` cache without a live DB.

```sh
cargo build --workspace
just test                                 # cargo nextest run --workspace (needs cargo-nextest)
cargo nextest run -p buckme-customer <name>   # single test, name filter
just fmt                                  # actually runs `cargo clippy --fix --allow-dirty --allow-staged`
cargo fmt --all                           # rustfmt
just deny                                 # cargo deny check -D warnings
```

Customer service (`cd src/services/customer`, uses its own `Justfile`):

```sh
cp .env.example .env
just up            # docker compose up -d --wait (postgres + rabbitmq)
just db-setup      # create DB, run migrations, `cargo sqlx prepare --workspace`
just run           # cargo r; listens on HTTP_ADDR / GRPC_ADDR from .env
just reset         # DELETES local DB and RabbitMQ data
```

After changing any `sqlx::query!` SQL or migration, rerun `just db-setup` so `.sqlx/` is regenerated, otherwise offline builds fail.

Web channel:

```sh
cargo run -p web-channel     # serves on 0.0.0.0:3000
```

## Architecture notes

### customer service (layered / ports and adapters)

`domain` (models, `ports.rs` traits, errors) -> `application` (`CustomerService`, generic over the repository and event-publisher ports) -> `infrastructure` (`postgres.rs`, `rabbitmq.rs` implement the ports) -> `interface` (`http`, `grpc`). `bin/main.rs` wires config (clap, env-driven), runs migrations from `migrations/` on startup, connects with `retry`, and serves HTTP and gRPC together. Domain value types (`email`, `nid`, `country`) validate on construction. Keep infrastructure types out of `domain`.

Events are published as JSON on one durable RabbitMQ topic exchange (`buckme-messaging`); routing keys and payload types live in `buckme-contracts` so producers and consumers share them. gRPC types come from `buckme-proto`, whose `build.rs` uses a vendored `protoc`, so no system protoc is needed.

### web channel

- Topcoat renders views server-side. `main.rs` builds the router with `module_router!().discover()`. Routes live in `src/routes/`, components in `src/ui/`.
- `main.rs` declares its own modules (`domain`, `ledger`, `store`, `routes`, `ui`), while `lib.rs` only exports `domain`. `domain/` is the SQLite-backed implementation (`Repository` -> `Service`). `ledger.rs` and `store.rs` are a legacy file-based ledger (`store.txt`) that only serves the `/d`, `/w`, `/t` routes.
- `domain/repository.rs` owns the schema bootstrap (`run_migrations`) and uses rusqlite. Pass query parameters with `named_params!`. Slices like `&[(":id", String)]` do not implement `Params` in rusqlite 0.39. `Repository::new_in_memory()` exists for tests.
- Assets: `build.rs` only generates Tailwind. At startup `bundle_assets()` in `main.rs` runs the Topcoat `Bundler` over the running executable, writes `assets/` next to the binary, and loads it. This replaces the `topcoat` CLI, and plain `cargo run` works. The `topcoat-asset` dependency with the `bundler` feature exists for this, because `topcoat` does not re-export that feature.
- `/tests/transfer_moves_money_between_accounts.rs` at the repo root is not part of any package (the root is virtual) and imports a `buckme` crate that no longer exists, so it is not compiled or run.

## Environment

- Rust >= 1.99 is required (Topcoat).
- The `dkc` Just recipe starts a dev container (`ghcr.io/leoborai/dkc`) with the repo mounted at `/app`.
