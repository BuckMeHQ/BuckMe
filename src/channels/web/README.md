# BuckMe · Web Channel

## Getting Started

```bash
cp ./.env.example ./.env
cargo r
```

## Architecture

C4 container diagram (level 2) of the Web Channel.

```mermaid
C4Container
    title Container diagram for the BuckMe Web Channel

    Person(user, "Customer", "Uses BuckMe from a web browser")

    System_Boundary(web, "Web Channel") {
        Container(server, "HTTP Server", "Rust, axum, clap, tracing", "bin/main.rs: parses HTTP_ADDR and DATABASE_PATH, logs where it listens, serves until shutdown")
        Container(ui, "Pages and Components", "Rust, Topcoat", "Server-rendered routes (index, dashboard, checking, savings, buck yourself) and UI components; Tailwind CSS bundled at startup")
        Container(domain, "Domain Service", "Rust", "Service and Repository: login, accounts, deposits and transfers")
        Container(ledger, "Legacy Ledger", "Rust", "Routes /d, /w, /t backed by a plain text store")
    }

    ContainerDb(sqlite, "SQLite Database", "SQLite, rusqlite", "Users, accounts and transactions; schema from sql/migrations.sql")
    ContainerDb(store, "Ledger Store", "Text file", "store.txt with account balances")

    Rel(user, server, "Visits", "HTTP")
    Rel(server, ui, "Routes pages to")
    Rel(server, ledger, "Routes /d, /w, /t to")
    Rel(ui, domain, "Calls")
    Rel(domain, sqlite, "Reads and writes", "SQL")
    Rel(ledger, store, "Reads and writes", "File I/O")
```
