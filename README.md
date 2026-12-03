# SimplePay for Laravel Rust

[SimplePay](https://simplepay.hu) online payment integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/simplepay`](https://github.com/NETipar/simplepay), the Laravel PHP package.

> [!WARNING]
> The port is under development. The crate is not on crates.io yet. This version has the configuration, the signatures, the error codes and the API's enums; it makes no API call yet.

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

The provider reads its settings from the environment. The variable names are the ones the PHP package uses, so an existing `.env` keeps working:

- `SIMPLEPAY_HUF_MERCHANT`, `SIMPLEPAY_HUF_SECRET_KEY`: the forint merchant account. `EUR` and `USD` have the same pair of variables. A currency gets a merchant account only when both are set.
- `SIMPLEPAY_SANDBOX`: whether API calls go to the SimplePay sandbox. Defaults to `true`.
- `SIMPLEPAY_TIMEOUT`: how many seconds a started payment stays open. Defaults to `600`.
- `SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID`, `SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME`: the settings of merchant-side Google Pay.

An invalid value, such as `SIMPLEPAY_TIMEOUT=soon`, stops the application at startup.

Your application may override a setting in `with_config`, which runs after the provider has read the environment:

```rust
use laravel::Application;
use netipar_simplepay::{Currency, Merchant, SimplePayConfig, SimplePayServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .with_config(|config, _| {
        let simplepay = config.section_mut::<SimplePayConfig>();

        simplepay.sandbox = false;
        simplepay
            .merchants
            .insert(Currency::Huf, Merchant::new("MERCHANT_ID", "secret-key"));
    })
    .create();
# let config = app.config().section::<SimplePayConfig>();
# assert!(!config.sandbox);
# assert_eq!(config.merchant(Currency::Huf).unwrap().id, "MERCHANT_ID");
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

### Signatures

SimplePay signs the exact bytes of a body with the merchant's secret key (HMAC-SHA384, in base64) and sends the result in the `Signature` header. The `signature` module signs and verifies the same way:

```rust
use netipar_simplepay::signature;

let body = r#"{"orderRef":"ORD-001"}"#;
let signature = signature::sign("secret-key", body);

assert!(signature::verify("secret-key", body, &signature));
```

### Error codes

`ErrorCode` knows SimplePay's error codes and their Hungarian descriptions. A code the package does not know yet is still a valid `ErrorCode`:

```rust
use netipar_simplepay::ErrorCode;

assert_eq!(ErrorCode::THREE_DS_CHALLENGE_REDIRECT.code(), 3004);
assert_eq!(ErrorCode::new(5083).to_string(), "[5083] Token times szükséges");
assert_eq!(ErrorCode::new(99999).description(), None);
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
