# Agent Guidelines for roles-giver-bot

## Commands
- **Build**: `cargo build`
- **Run**: `cargo run`
- **Check**: `cargo check`
- **Test**: `cargo test` (run all tests)
- **Single test**: `cargo test <test_name>` or `cargo test -- --exact <test_name>`
- **Lint**: `cargo clippy`
- **Format**: `cargo fmt`

## Code Style
- **Imports**: Group std imports first, then external crates. Use selective imports.
- **Naming**: PascalCase for structs/types, snake_case for variables/functions.
- **Error handling**: Use `.expect()` for required env vars, `if let Err(why)` for recoverable errors.
- **Async**: Use `#[async_trait]` for event handlers.
- **Logging**: Use `println!` for debug output.
- **Pattern matching**: Prefer `matches!` macro and `if let` for concise checks.
- **Environment**: Access via `std::env::var()` with appropriate error handling.