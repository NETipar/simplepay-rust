# Contribution Guide

Thank you for considering contributing to SimplePay for Laravel Rust! Please review the following guidelines before submitting a pull request.

For significant changes, please open an issue first so we can discuss the approach.

## Process

1. Fork the project
2. Create a new branch
3. Code, test, commit, and push
4. Open a pull request detailing your changes

## Guidelines

- Ensure the formatting and the lints pass; see [Lint](#lint).
- Send a coherent commit history, making sure each commit in your pull request is meaningful.
- You may need to [rebase](https://git-scm.com/book/en/v2/Git-Branching-Rebasing) to avoid merge conflicts.
- Please remember that we follow [SemVer](https://semver.org/). Until 1.0, a minor version may break the API.
- The guides are bilingual: change `docs/en/` and `docs/hu/` together.

## Setup

Clone your fork. The repository pins the stable Rust toolchain in `rust-toolchain.toml`; the minimum supported Rust version is in `Cargo.toml`.

## Lint

Check the formatting and lint your code:

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --locked --all-targets --all-features -- -D warnings
```

## Tests

Run all tests. The examples of the README and of the guides run as doctests:

```bash
cargo test --locked --all-features
```

The tests in `tests/sandbox.rs` call SimplePay's sandbox, so they are ignored by default. Run them with a sandbox merchant account when you change what the package sends or reads; SimplePay publishes demo accounts in its "Demo data" document:

```bash
SIMPLEPAY_HUF_MERCHANT=... SIMPLEPAY_HUF_SECRET_KEY=... cargo test --test sandbox -- --ignored --test-threads=1
```
