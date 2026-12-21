# Rust

Use stable Rust and the committed Cargo.lock. Keep dependencies in Cargo.toml and review lockfile changes with the code that needs them.

Keep argument parsing and tracing setup in main.rs. Pass the output writer to the library so tests can capture results. Model expected failures with thiserror and add anyhow context at the executable boundary.

Run these checks before opening a PR.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
