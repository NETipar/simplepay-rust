# SimplePay for Laravel Rust

This repository is a Laravel Rust package: a library crate that integrates with an application through a service provider. It is the Rust port of the Laravel PHP package [`netipar/simplepay`](https://github.com/NETipar/simplepay). Keep the package focused, idiomatic, and easy for Laravel Rust developers to install, test, and maintain.

## Package Conventions

- Use the framework's native package APIs (`ServiceProvider`, `Registrar`, derived `Section` config) before adding abstractions. The package does not depend on third-party package helpers.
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

- `src/provider.rs`: `SimplePayServiceProvider` discovers the package's config sections and registers the `SimplePay` singleton.
- `src/config.rs`: `SimplePayConfig`, a derived `Section` read from the environment; an application overrides fields in `with_config`.
- `src/simplepay.rs`: `SimplePay`, the client handlers receive as `Inject<SimplePay>`.
- `tests/provider.rs`: a host application built with `for_testing`, exercising the provider through a routed request.

## Release

- `publish = false` stays in `Cargo.toml` until the first release is explicitly authorized. Never publish autonomously.
