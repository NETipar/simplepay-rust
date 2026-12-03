# Starting a payment

`payment().start()` sends the payment to SimplePay and returns the URL of the payment page, where you send the customer.

## Basic usage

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
        route!(netipar_simplepay::back)?,
    )
    .methods([PaymentMethod::Card])
    .invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"));

    let response = simplepay.payment().start(&request).await?;

    // Store response.transaction_id with your order, then send the customer to the payment page.
    Ok(Redirect::to(response.payment_url))
}
```

The arguments of `PaymentRequest::new` are the currency, the amount, your order reference, the customer's email address, the language of the payment page, and the URL where SimplePay sends the customer back. `route!(netipar_simplepay::back)` is the package's own [back route](back-url.md).

Amounts are decimals (`netipar_simplepay::Decimal`, re-exported from `rust_decimal`). A whole number such as `2500` converts on its own; build a fraction with `Decimal::new(2550, 2)` for 25.50.

## The response

- `transaction_id`: the identifier SimplePay gave the transaction.
- `payment_url`: the payment page to send the customer to.
- `timeout`: when the payment times out.
- `tokens`: the recurring tokens of a card registration; see [Card storage](card-storage.md).

## Two-step payment

`.two_step(true)` only reserves the amount. Charge all or part of it later with `finish()`; see [Query, refund and cancel](query-refund-cancel.md). On a two-step merchant account, `.two_step(false)` charges the amount at once.

## Optional fields

```rust
use std::time::Duration;

use netipar_simplepay::{Address, Currency, Decimal, Item, PaymentMethod, PaymentRequest};

let request = PaymentRequest::new(
    Currency::Eur,
    Decimal::new(2550, 2),
    "ORDER-124",
    "customer@example.com",
    "EN",
    "https://example.com/simplepay/back",
)
.methods([PaymentMethod::Card, PaymentMethod::Wire])
.timeout(Duration::from_secs(15 * 60))
.customer("John Doe")
.invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1").company("Example Ltd."))
.delivery(Address::new("Jane Doe", "hu", "Debrecen", "4024", "Side Street 2"))
.items([
    Item::new("Product", 10).quantity(2).reference("SKU-1").description("Blue, size M"),
    Item::new("Gift wrap", Decimal::new(550, 2)),
])
.shipping_cost(5)
.discount(Decimal::new(250, 2))
.three_ds_req_auth_method("02");
```

- `methods`: the ways the customer may pay. A request offers the card alone unless you set them.
- `timeout`: how long the payment stays open, instead of `SIMPLEPAY_TIMEOUT`.
- `shipping_cost` and `discount`: SimplePay adds the first to the amount to pay and takes the second off it.
- `three_ds_req_auth_method`: how the customer is registered with you: `01` for a guest, `02` for a customer registered with you, `05` for a third-party login.

## Data the customer gives on the payment page

When you don't know the customer's email address, billing data or delivery address, the payment page can ask for them:

```rust
use netipar_simplepay::{Currency, PaymentRequest};

// An empty email address is left out of the request.
let request = PaymentRequest::new(Currency::Huf, 2500, "ORDER-125", "", "HU", "https://example.com/simplepay/back")
    .may_select_email(true)
    .may_select_invoice(true)
    .may_select_delivery(["HU", "AT"]);
```

`may_select_delivery` lists the two-letter codes of every country you deliver to; the customer chooses from them.

## A URL for each outcome

SimplePay sends the customer back to the single `url` after every outcome. To use a page for each one, pass `urls`; SimplePay then ignores `url`.

```rust
use netipar_simplepay::{Currency, PaymentRequest, RedirectUrls};

let request = PaymentRequest::new(Currency::Huf, 2500, "ORDER-126", "customer@example.com", "HU", "https://example.com/simplepay/back")
    .urls(RedirectUrls::new(
        "https://example.com/payment/success",
        "https://example.com/payment/fail",
        "https://example.com/payment/cancel",
        "https://example.com/payment/timeout",
    ));
```

These pages receive the signed `r` and `s` query parameters too. Verify them with `simplepay.payment().handle_back(r, s)`; see [Back URL](back-url.md).

## Paying from a mobile application

`.mobile_app_back_url("myapp://payment/123")` names the deeplink where the Simple application sends the customer back to your mobile application.

## Reusing an order reference

The order reference identifies the order in your system. The reference of a failed transaction can be sent again until the first successful payment. Every start creates a new SimplePay transaction, so store the transaction identifier of each attempt.

## Payment methods and currencies

- `PaymentMethod::Card`: bank card. `PaymentMethod::Wire`: bank transfer. `PaymentMethod::Eam`: instant payment; see [Instant payment and Apple Pay](instant-payment-and-apple-pay.md).
- `Currency::Huf`, `Currency::Eur`, `Currency::Usd`. Each needs a merchant account of its own; see [Configuration](configuration.md).
