default:
    @just --list

# Dependency check, as CI runs it: warnings are errors (needs cargo-deny)
deny:
    cargo deny check -D warnings

# Runs the Development Kit Container
dkc:
    docker pull ghcr.io/leoborai/dkc:latest
    docker run -it --rm \
        -v $(pwd):/app \
        -w /app \
        ghcr.io/leoborai/dkc:latest

# Formats project code
fmt:
    cargo clippy --fix --allow-dirty --allow-staged

# Run every test (needs Rust 1.99).
test:
    cargo nextest run --workspace
