# Configuration

The service provider reads the package's settings from the environment when the application starts. There is no configuration file to publish: you override a setting in your application's `with_config` callback.

## Registering the provider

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

## Environment variables

The variable names are the ones the PHP package uses, so an existing `.env` keeps working.

```env
SIMPLEPAY_SANDBOX=true
SIMPLEPAY_HUF_MERCHANT=your_huf_merchant_id
SIMPLEPAY_HUF_SECRET_KEY=your_huf_secret_key
SIMPLEPAY_EUR_MERCHANT=your_eur_merchant_id
SIMPLEPAY_EUR_SECRET_KEY=your_eur_secret_key
SIMPLEPAY_TIMEOUT=600
SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID=your_google_pay_merchant_id
SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME="Your Shop"
```

- `SIMPLEPAY_SANDBOX`: whether API calls go to the SimplePay sandbox. Defaults to `true`; set it to `false` in production.
- `SIMPLEPAY_HUF_MERCHANT`, `SIMPLEPAY_HUF_SECRET_KEY`: the forint merchant account. `EUR` and `USD` have the same pair of variables.
- `SIMPLEPAY_TIMEOUT`: how many seconds a started payment stays open. Defaults to `600`.
- `SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID`, `SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME`: only needed for [Google Pay on your own checkout page](google-pay.md).

An invalid value, such as `SIMPLEPAY_TIMEOUT=soon`, stops the application at startup and names the variable.

## Merchants per currency

SimplePay issues a separate merchant account for each currency. Configure only the currencies you accept: a currency gets a merchant account only when both of its variables are set. A call in a currency without a merchant account fails with `Error::MerchantNotConfigured` before anything is sent.

## Overriding settings in code

`with_config` runs after the provider has read the environment, so it can change single settings:

```rust
use std::time::Duration;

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
        simplepay.timeout = Duration::from_secs(15 * 60);
        simplepay
            .merchants
            .insert(Currency::Huf, Merchant::new("MERCHANT_ID", "secret-key"));
    })
    .create();
# let config = app.config().section::<SimplePayConfig>();
# assert_eq!(config.api_url(), "https://secure.simplepay.hu/payment");
# assert_eq!(config.merchant(Currency::Huf).unwrap().id, "MERCHANT_ID");
```

The `Debug` output of the configuration hides the secret keys.

## Sandbox mode

The package chooses the API host by the `sandbox` setting:

- Sandbox: `https://sandbox.simplepay.hu/payment`, and `https://sandbox.simplepay.hu` for card data.
- Live: `https://secure.simplepay.hu/payment`, and `https://securepay.simplepay.hu` for card data.

You rarely need to change these URLs. `SimplePayConfig::api` holds them, for a test that points the package at a stand-in server.

## Logging

The client writes a `debug` event for every request and response on the `netipar_simplepay` tracing target. Enable it with a log level such as:

```env
LOG_LEVEL=info,netipar_simplepay=debug
```

Card numbers, expiry dates, verification codes, card secrets, tokens, the data of an external 3DS check and bank account numbers never reach the log: `[masked]` stands in their place.

## Differences from the PHP package

- There is no configuration file and no `vendor:publish` step.
- `SIMPLEPAY_LOG_CHANNEL` is not read: logging goes through `tracing`, as above.
- `SIMPLEPAY_BACK_URL` and `SIMPLEPAY_AUTO_CHALLENGE` are not read. A payment uses the `url` you pass to its request, and your application handles a 3DS challenge itself; see [Error codes](error-codes.md).
