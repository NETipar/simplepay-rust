# SimplePay for Laravel Rust

This repository is a Laravel Rust package: a library crate that integrates with an application through a service provider. It is the Rust port of the Laravel PHP package [`netipar/simplepay`](https://github.com/NETipar/simplepay). Keep the package focused, idiomatic, and easy for Laravel Rust developers to install, test, and maintain.

## Package Conventions

- Use the framework's native package APIs (`ServiceProvider`, `Registrar`, typed config sections) before adding abstractions. The package does not depend on third-party package helpers.
- Keep `laravel-rust` default features disabled, so the package never forces Inertia or MiniJinja on an application. Put test-only framework features under `[dev-dependencies]`.
- Require `laravel-rust` with a caret version, never an exact pin: an exact pin conflicts with the version an application chose.
- Keep the crate name (`netipar-simplepay`), the import name (`netipar_simplepay`), Cargo metadata, documentation, and examples aligned.
- Keep tests focused on observable package behavior through the public API: provider wiring, configuration, routes, and documentation promises.
- The examples in `README.md` and in the Markdown guides under `docs/` run as doctests (`build.rs` hands the guides to rustdoc). Hide setup on `# ` lines, and assert what the example promises.

## Port Rules

- The PHP package is the reference for behavior and for the wire format. Request bodies carry the field names of the official SimplePay SDK samples; when porting a request, take the expected body from the PHP package's `tests/Unit/RequestPayloadTest.php`.
- Keep the `SIMPLEPAY_*` environment variable names of the PHP package, so an existing `.env` keeps working.
- SimplePay signs the exact bytes of a body (HMAC-SHA384, base64). Serialize a body once, sign those bytes, and send the same bytes; verify signatures over the raw bytes received.
- Do not port the PHP package's deprecated constructor parameters.

## Quick Commands

- Formatting check: `cargo fmt --all -- --check`
- Lints: `cargo clippy --locked --all-targets -- -D warnings`
- Tests: `cargo test --locked --all-targets`
- Doctests: `cargo test --locked --doc`
- Documentation: `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps`
- Package contents: `cargo package --locked --list`

## Architecture

- `src/provider.rs`: `SimplePayServiceProvider` sets the package's config section from the environment and registers the `SimplePay` singleton.
- `src/config.rs`: `SimplePayConfig` is built by `from_env` with `Env::get`, which records an invalid value so the application refuses to start. Merchant accounts are keyed by `Currency` (`merchant`, `merchant_by_id`); `Merchant` hides its secret key in `Debug`. An application overrides fields in `with_config`.
- `src/signature.rs`: `signature::sign` and `signature::verify` (HMAC-SHA384, base64, over raw bytes; the key is trimmed, as in the PHP package).
- `src/enums.rs`: values the package sends are closed enums (`Currency`, `PaymentMethod`, `TransactionType`), where an unknown value is a read error. Values SimplePay sends are open enums (`PaymentStatus`, `BackEvent`) with an `Unknown(String)` variant, so a new value never breaks reading a response or a notification.
- `src/error_code.rs`: `ErrorCode` wraps any number; the `known_codes!` rows define the constants and the Hungarian descriptions, mirroring the PHP package's `ErrorCode` enum. Add a new code to both packages.
- `src/error.rs`: `Error` (non-exhaustive) and `ApiError`, which keeps the codes and the whole response body.
- `src/simplepay.rs`: `SimplePay`, the client handlers receive as `Inject<SimplePay>`.
- `tests/`: one file per area, through the public API. `tests/provider.rs` builds a host application with `for_testing`; the expected signatures and messages come from the PHP package.

## Release

- `publish = false` stays in `Cargo.toml` until the first release is explicitly authorized. Never publish autonomously.
