# SimplePay for Laravel Rust

This repository is a Laravel Rust package: a library crate that integrates with an application through a service provider. It is the Rust port of the Laravel PHP package [`netipar/simplepay`](https://github.com/NETipar/simplepay). Keep the package focused, idiomatic, and easy for Laravel Rust developers to install, test, and maintain.

## Package Conventions

- Use the framework's native package APIs (`ServiceProvider`, `Registrar`, typed config sections) before adding abstractions. The package does not depend on third-party package helpers.
- Keep `laravel-rust` default features disabled, so the package never forces Inertia or MiniJinja on an application. Put test-only framework features under `[dev-dependencies]`.
- Require `laravel-rust` with a caret version, never an exact pin: an exact pin conflicts with the version an application chose.
- Keep the crate name (`netipar-simplepay`), the import name (`netipar_simplepay`), Cargo metadata, documentation, and examples aligned.
- Keep tests focused on observable package behavior through the public API: provider wiring, configuration, routes, and documentation promises.
- The examples in `README.md` and in the Markdown guides under `docs/` run as doctests (`build.rs` hands the guides to rustdoc). Hide setup on `# ` lines, and assert what the example promises. Never indent a code block with four spaces in a guide: rustdoc would run it as Rust.
- Consumer documentation is bilingual: keep `docs/en/` and `docs/hu/` in sync with each other and with the README. A Hungarian guide has the same code blocks as its English pair, with English code comments; only the prose is translated. The README's Documentation table lists every guide in both languages.
- `docs/en/error-codes.md` and `docs/hu/hibakodok.md` list every code of `src/error_code.rs` with an English and a Hungarian description. Add a new code to both tables.

## Port Rules

- The PHP package is the reference for behavior and for the wire format. Request bodies carry the field names of the official SimplePay SDK samples; when porting a request, take the expected body from the PHP package's `tests/Unit/RequestPayloadTest.php`.
- Keep the `SIMPLEPAY_*` environment variable names of the PHP package, so an existing `.env` keeps working.
- The official SimplePay SDK samples and documentation are the reference for fields the PHP package doesn't have. The port sends those too: `maySelectEmail`, `maySelectInvoice`, `maySelectDelivery`, `mobilApp`, `onlyCardReg`, `legacyCardRegister` and `legacyRecurring` on a start; `legacyRecurring` on a OneClick payment; `3DSecExternal`, `shippingCost`, `discount` and `pocket` on an auto payment; the optional fields and query filters of Request to Pay.
- SimplePay signs the exact bytes of a body (HMAC-SHA384, base64). Serialize a body once, sign those bytes, and send the same bytes; verify signatures over the raw bytes received.
- Do not port the PHP package's deprecated constructor parameters.

## Quick Commands

- Formatting check: `cargo fmt --all -- --check`
- Lints: `cargo clippy --locked --all-targets --all-features -- -D warnings`
- Tests: `cargo test --locked --all-targets --all-features` (and once without `--all-features`: the default build serves no assets)
- Doctests: `cargo test --locked --doc --all-features`
- Documentation: `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features`
- Package contents: `cargo package --locked --list`; build from the packaged files alone: `cargo package --locked --all-features`
- Sandbox smoke test (ignored by default; needs the network and a sandbox merchant account, such as the demo accounts of SimplePay's "Demo data" document): `SIMPLEPAY_HUF_MERCHANT=... SIMPLEPAY_HUF_SECRET_KEY=... cargo test --test sandbox -- --ignored --test-threads=1`

## Architecture

- `src/provider.rs`: `SimplePayServiceProvider` sets the package's config section from the environment and registers the `SimplePay` singleton. With the `assets` Cargo feature it also embeds `public/` (SimplePay's logos, copied from the PHP package without the designers' source files) and serves it under `/vendor/simplepay`; the feature is off by default, because the images add about 5.5 MB to an application's binary.
- `src/config.rs`: `SimplePayConfig` is built by `from_env` with `Env::get`, which records an invalid value so the application refuses to start. Merchant accounts are keyed by `Currency` (`merchant`, `merchant_by_id`); `Merchant` hides its secret key in `Debug`. An application overrides fields in `with_config`.
- `src/signature.rs`: `signature::sign` and `signature::verify` (HMAC-SHA384, base64, over raw bytes; the key is trimmed, as in the PHP package).
- `src/enums.rs`: values the package sends are closed enums (`Currency`, `PaymentMethod`, `TransactionType`), where an unknown value is a read error. Values SimplePay sends are open enums (`PaymentStatus`, `BackEvent`) with an `Unknown(String)` variant, so a new value never breaks reading a response or a notification.
- `src/error_code.rs`: `ErrorCode` wraps any number; the `known_codes!` rows define the constants and the Hungarian descriptions, mirroring the PHP package's `ErrorCode` enum. Add a new code to both packages.
- `src/error.rs`: `Error` (non-exhaustive) and `ApiError`, which keeps the codes and the whole response body.
- `src/simplepay.rs`: `SimplePay`, the client handlers receive as `Inject<SimplePay>`. It hands out the services, which mirror the PHP package's: `payment()` (`src/payment.rs`: start, finish, refund, query, status, cancel, EAM, Apple Pay, Google Pay), `card_storage()` (`src/card_storage.rs`), `auto_payment()` (`src/auto_payment.rs`, the card data host) and `rtp()` (`src/rtp.rs`). A method keeps its PHP name where Rust allows it; PHP's `do` is `do_payment` (card storage) and `do_payments` (Request to Pay).
- `src/wire.rs`: what the services share when they build a body: the JSON object of a request, the ISO 8601 moment a duration from now (`laravel::now()`, so tests can stop the clock), and random hexadecimal text.
- `src/http.rs`: the two routes the provider registers. `ipn` (`POST /simplepay/ipn`, in the neutral `routes` group: no session, no CSRF) verifies the raw body, dispatches the events of `src/events.rs`, and acknowledges the IPN with the body it received plus `receiveDate`, edited as text so the fields stay exactly as they arrived, and signed. An IPN that doesn't verify gets `401`; a failing listener fails the request, so SimplePay resends. `back` (`GET /simplepay/back`, in the `web` group) verifies `r` and `s` and hands the result to the `BackResponder` in the container, which an application replaces with `services.instance(..)`. Both handlers are public, because routes are identified by their handlers (`route!(netipar_simplepay::back)`).
- `payment().handle_ipn` and `handle_back` do the verification for a route of the application's own.
- `do_google_pay` turns error code 3004 with a `redirectUrl` into a normal `GooglePayResponse`; the other calls return it as `Error::Api`, as the PHP package does.
- `src/client.rs`: the internal client. It adds `merchant`, `salt` and `sdkVersion` (`SDK_VERSION`) to a body, serializes it once, signs those bytes and sends them through a dedicated `laravel::http::client::Client`, so `client::fake()` intercepts the calls in tests. It turns an HTTP error status into `Error::Http`, requires a `Signature` on the response and verifies it (stricter than the PHP package, which accepts an unsigned response), and turns a non-empty `errorCodes` list into `Error::Api`. It logs requests and responses on the `netipar_simplepay` tracing target with card data and tokens masked.
- `src/dto/`: request and response bodies. A request has private fields, a `new` with the required values in the PHP constructor's order, and chainable setters (`setters!`) for the optional ones; it serializes to the official field names. A value a request computes at send time (`timeout`, `deadline`, a generated `packageRef`) is added by the service, not by the DTO. `BrowserData` is the exception to the builder shape: its eight required values make a struct literal clearer. Secrets and personal financial data (`cardSecret`, tokens, card data, the identifier and cryptogram of an external 3DS check, the customer's bank account number) are held in `dto::secret::Secret`, so a request's `Debug` output never shows them; the same fields are in the client's `MASKED_KEYS`, so the log never shows them either. A new secret field needs both. A response is a `#[non_exhaustive]` struct with public fields. Amounts are `rust_decimal::Decimal`, sent as JSON numbers with the opt-in `rust_decimal::serde::float` serializers (never enable `serde-float` or other crate-wide serde features: Cargo would apply them to the application too). Identifiers that SimplePay sends as a number or as text are read with `dto::lenient`.
- `tests/sandbox.rs`: the only tests that leave the machine. They call SimplePay's sandbox with the merchant accounts of the environment, start transactions without paying them, and check that SimplePay accepts the package's requests, signs every response and answers in the shape the package reads. Run them before a release and when a request body or a response type changes. A paid transaction (refund, finishing a two-step payment, IPN), a stored card and a wallet token need a browser, so they stay uncovered.
- `tests/`: one file per area, through the public API. `tests/provider.rs` builds a host application with `for_testing`; the tests of the API calls (`payment`, `card_storage`, `auto_payment`, `wallets`, `rtp`) fake the SimplePay API with signed responses and compare each sent body, as a whole, with the PHP package's; their shared helpers are in `tests/common/mod.rs`. The expected signatures and messages come from the PHP package and from SimplePay's developer documentation.

## Release

- Never tag, publish, or create a GitHub release autonomously: each of them needs the maintainer's explicit approval.
- A release is a GitHub release tagged `v<version>`, where `<version>` is the `version` of `Cargo.toml` (and of `Cargo.lock`), raised in a pull request before the release. Until 1.0 a breaking change raises the minor version.
- Write the release's description by hand, for the crate's users, under the headings of `CHANGELOG.md` (`### Added`, `### Changed`, `### Fixed`, `### Documentation`): the changelog workflow copies it into the changelog as it is. GitHub's generated notes only list pull request titles; `.github/release.yml` groups them by label (`breaking`, `enhancement`, `bug`, `documentation`, `dependencies`, `maintenance`; `skip-changelog` leaves one out), which helps to collect what changed.
- `.github/workflows/publish.yml` runs when the release is published: it checks that the tag is the crate's version, then publishes to crates.io with Trusted Publishing (no stored token), in the `release` environment. It skips a version that is already on crates.io.
- The crate's settings on crates.io name the trusted publisher: owner `NETipar`, repository `simplepay-rust`, workflow `publish.yml`, environment `release`. Renaming the workflow file or the environment stops publishing until those settings follow. `0.1.0` was published by hand, because crates.io lets a workflow publish only a crate that already exists.
- `.github/workflows/update-changelog.yml` then writes the release's description into `CHANGELOG.md` on `main` and moves the `Unreleased` compare link. Don't edit released sections by hand.
- Before a release: update the lockfile (`cargo update`), because an application that installs the crate resolves the newest compatible dependencies, not the crate's lockfile; then run the full validation of Quick Commands, the package build, and the sandbox smoke test.
