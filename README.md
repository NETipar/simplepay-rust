# SimplePay for Laravel Rust

[SimplePay](https://simplepay.hu) online payment integration for [Laravel Rust](https://github.com/laravel/rust) applications. It is the Rust port of [`netipar/simplepay`](https://github.com/NETipar/simplepay), the Laravel PHP package.

> [!WARNING]
> The port is under development. The crate is not on crates.io yet. This version starts, finishes, refunds, queries and cancels payments; card storage, Request to Pay, Apple Pay, Google Pay and the IPN and back routes are not ported yet.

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

Inject the client into a handler, and reach the payment calls through `payment()`.

### Start a payment

```rust
use laravel::container::Inject;
use laravel::prelude::*;
use netipar_simplepay::{Address, Currency, PaymentMethod, PaymentRequest, SimplePay};

pub async fn pay(simplepay: Inject<SimplePay>) -> laravel::Result<Redirect> {
    let request = PaymentRequest::new(
        Currency::Huf,
        2500,
        "ORDER-123",
        "customer@example.com",
        "HU",
        "https://example.com/simplepay/back",
    )
    .methods([PaymentMethod::Card])
    .invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"));

    let response = simplepay.payment().start(&request).await?;

    // Store response.transaction_id with your order, then send the customer to the payment page.
    Ok(Redirect::to(response.payment_url))
}
```

Amounts are decimals (`netipar_simplepay::Decimal`, re-exported from `rust_decimal`); a whole number such as `2500` converts on its own. The payment times out after `SIMPLEPAY_TIMEOUT` seconds unless the request sets its own `timeout`.

### Two-step payment

Start the payment with `.two_step(true)` to only reserve the amount, then charge all or part of it:

```rust
use netipar_simplepay::{Currency, Error, FinishRequest, FinishResponse, SimplePay};

pub async fn capture(simplepay: &SimplePay, transaction_id: u64) -> Result<FinishResponse, Error> {
    // Charges 20 000 of the 25 400 forints the payment reserved.
    let request = FinishRequest::new(Currency::Huf, transaction_id, "ORDER-123", 20_000, 25_400);

    simplepay.payment().finish(&request).await
}
```

### Refund, query, status and cancel

`query`, `status` and `cancel` take the transaction's SimplePay identifier or your order reference:

```rust
use netipar_simplepay::{Currency, Error, PaymentStatus, RefundRequest, SimplePay};

pub async fn examples(simplepay: &SimplePay) -> Result<(), Error> {
    let payment = simplepay.payment();

    let refund = payment
        .refund(&RefundRequest::new(Currency::Huf, 502_272_810, "ORDER-123", 1000))
        .await?;
    println!("{} is left of the payment", refund.remaining_total);

    // The transaction with its details...
    let transaction = payment.query(Currency::Huf, 502_272_810).await?;
    println!("{} paid {}", transaction.order_ref, transaction.total);

    // ...or only its status, which is lighter and suits polling.
    let status = payment.status(Currency::Huf, "ORDER-123").await?;
    if status.end_state && status.status == PaymentStatus::Finished {
        // Fulfil the order.
    }

    payment.cancel(Currency::Huf, "ORDER-124").await?;

    Ok(())
}
```

### Errors

Every call returns `netipar_simplepay::Error`. When SimplePay answers with error codes, the error is `Error::Api`, which keeps the codes and the whole response body:

```rust
use netipar_simplepay::{Error, ErrorCode};

fn describe(error: &Error) -> String {
    match error {
        Error::Api(api) if api.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT) => {
            // The customer has to complete a 3DS challenge at this URL.
            format!("redirect to {}", api.body()["redirectUrl"])
        }
        other => other.to_string(),
    }
}
```

### Logging

The client writes a `debug` event for every request and response on the `netipar_simplepay` target, with card data and tokens masked. Enable it with a log level such as `LOG_LEVEL=info,netipar_simplepay=debug`.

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
