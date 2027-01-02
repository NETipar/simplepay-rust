# Instant payment and Apple Pay

## Instant payment (EAM, qvik)

`payment().start_eam()` starts an instant payment, which the customer approves in their banking application. It returns SimplePay's response as it is, as a `serde_json::Value`.

```rust
use std::time::Duration;

use netipar_simplepay::{Currency, EamStartRequest, Error, SimplePay};

pub async fn start(simplepay: &SimplePay) -> Result<(), Error> {
    let request = EamStartRequest::new(
        Currency::Huf,
        3000,
        "ORDER-EAM-1",
        "customer@example.com",
        "https://example.com/simplepay/back",
    )
    .eam_type(4)
    .language("HU")
    .timeout(Duration::from_secs(5 * 60));

    let response = simplepay.payment().start_eam(&request).await?;
    println!("{response}");

    Ok(())
}
```

`eam_type` says how the customer starts the payment:

- `1`: QR code (the default)
- `2`: deeplink
- `3`: NFC
- `4`: QR code and deeplink
- `5`: QR code and NFC
- `6`: deeplink and NFC
- `7`: all three

The request also takes the optional fields of a [payment start](payment-start.md): `invoice`, `delivery`, `items`, `customer`, `shipping_cost`, `discount`, `two_step`, `urls`, `may_select_email`, `may_select_invoice` and `may_select_delivery`.

```rust
use netipar_simplepay::{Address, Currency, EamStartRequest};

let request = EamStartRequest::new(Currency::Huf, 3000, "ORDER-EAM-2", "customer@example.com", "https://example.com/simplepay/back")
    .invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"))
    .delivery(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"))
    .shipping_cost(500)
    .two_step(false);
```

A transaction that is still in the `INIT` status can be cancelled with `payment().cancel()`; see [Query, refund and cancel](query-refund-cancel.md). In SimplePay's sandbox a started instant payment is `INPAYMENT` at once, and the cancellation is refused.

## Apple Pay on your own checkout page

Apple Pay takes two calls: one starts a session for your registered domain, the other completes the payment with the token Apple Pay gave the page.

```rust
use netipar_simplepay::{ApplePayDoRequest, ApplePayStartRequest, Currency, Error, SimplePay};

pub async fn start(simplepay: &SimplePay) -> Result<serde_json::Value, Error> {
    let request = ApplePayStartRequest::new(
        Currency::Huf,
        1500,
        "ORDER-AP-1",
        "customer@example.com",
        "https://example.com/simplepay/back",
        "shop.example.com",
    );

    // Hand the response to Apple Pay on the page.
    simplepay.payment().start_apple_pay(&request).await
}

pub async fn complete(simplepay: &SimplePay, transaction_id: u64, token: &str) -> Result<(), Error> {
    simplepay
        .payment()
        .do_apple_pay(&ApplePayDoRequest::new(Currency::Huf, transaction_id, "ORDER-AP-1", token))
        .await?;

    Ok(())
}
```

The last argument of `ApplePayStartRequest::new` is the fully qualified domain name registered for Apple Pay at SimplePay. The token of `ApplePayDoRequest` is sent as `applePayToken`; the request's `Debug` output and the request log hide it.

The session also takes `invoice`, `delivery`, `items`, `customer`, `shipping_cost`, `discount` and `three_ds_req_auth_method`, with the same meaning as on a [payment start](payment-start.md):

```rust
use netipar_simplepay::{Address, ApplePayStartRequest, Currency};

let request = ApplePayStartRequest::new(
    Currency::Huf,
    1500,
    "ORDER-AP-2",
    "customer@example.com",
    "https://example.com/simplepay/back",
    "shop.example.com",
)
.invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"))
.three_ds_req_auth_method("02");
```

For Google Pay, see [Google Pay on your own checkout page](google-pay.md).
