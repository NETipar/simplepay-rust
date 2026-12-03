# SimplePay for Laravel Rust

[SimplePay](https://simplepay.hu) online payment integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/simplepay`](https://github.com/NETipar/simplepay), the Laravel PHP package.

> [!WARNING]
> The port is under development. The crate is not on crates.io yet, and this version only wires the package into an application: it registers the configuration and the client, without any API call.

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.1.5+. Until the first release, add the crate as a Git dependency:

```toml
[dependencies]
netipar-simplepay = { git = "https://github.com/NETipar/simplepay-rust" }
```

Then register the service provider in your application's `src/app.rs`:

```rust
use laravel::Application;
use netipar_simplepay::SimplePayServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .create();
# assert!(app.config().section::<netipar_simplepay::SimplePayConfig>().sandbox);
```

## Configuration

The provider reads its settings from the environment:

- `SIMPLEPAY_SANDBOX`: whether API calls go to the SimplePay sandbox. Defaults to `true`.

Your application may override a setting in `with_config`, which runs after the provider has read the environment:

```rust
use laravel::Application;
use netipar_simplepay::{SimplePayConfig, SimplePayServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .with_config(|config, _| {
        config.section_mut::<SimplePayConfig>().sandbox = false;
    })
    .create();
# assert!(!app.config().section::<SimplePayConfig>().sandbox);
```

## Usage

Inject the client into a handler:

```rust
use laravel::container::Inject;
use netipar_simplepay::SimplePay;

pub async fn environment(simplepay: Inject<SimplePay>) -> &'static str {
    if simplepay.is_sandbox() { "sandbox" } else { "live" }
}
```

## Testing

```sh
cargo test --locked --all-targets
cargo test --locked --doc
```

The examples in this README and in the guides under `docs/` run as doctests.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
