# Request to Pay (RTP)

With Request to Pay you send a payment request to the customer, who approves it in their bank's interface or mobile application; the bank then transfers the amount. A request can be sent alone or in a batch.

## Start a payment request

`rtp().start()` starts one payment request and returns the URL to send the customer to.

```rust
use laravel::container::Inject;
use laravel::prelude::*;
use netipar_simplepay::{Currency, RtpStartRequest, SimplePay};

pub async fn pay(simplepay: Inject<SimplePay>) -> laravel::Result<Redirect> {
    let request = RtpStartRequest::new(
        Currency::Huf,
        5000,
        "RTP-001",
        "customer@example.com",
        route!(netipar_simplepay::back)?,
        "John Doe",
    )
    .additional_info("Invoice 42");

    let response = simplepay.rtp().start(&request).await?;

    Ok(Redirect::to(response.payment_url))
}
```

The arguments are the currency, the amount, your order reference, the customer's email address, the URL where SimplePay sends the customer back, and the customer's name. `additional_info` is the announcement shown with the bank transfer.

The customer has to pay by the request's `deadline` (an ISO 8601 moment). Without one, the deadline is the request's `timeout` from now, or two hours and five minutes when it sets neither, as in the official SDK sample.

The request also takes `invoice`, `delivery`, `items`, `shipping_cost`, `discount`, `language` and the `may_select_*` switches, as a [normal payment](payment-start.md) does.

### A URL for each outcome

Request to Pay adds a `pending` outcome to those of a card payment: the customer gave a bank account, and the transfer hasn't arrived yet.

```rust
use netipar_simplepay::{Currency, RedirectUrls, RtpStartRequest};

let request = RtpStartRequest::new(Currency::Huf, 5000, "RTP-002", "customer@example.com", "https://example.com/simplepay/back", "John Doe")
    .urls(
        RedirectUrls::new(
            "https://example.com/payment/success",
            "https://example.com/payment/fail",
            "https://example.com/payment/cancel",
            "https://example.com/payment/timeout",
        )
        .pending("https://example.com/payment/pending"),
    );
```

On the package's [back route](back-url.md) the pending redirect arrives as `BackEvent::Pending`. The customer may finish the payment in a banking application and never return to the browser, so don't rely on the redirect: fulfil the order from the [IPN](ipn-webhook.md).

## Batch of payment requests

`rtp().do_payments()` sends several payment requests at once, as a package.

```rust
use netipar_simplepay::{Currency, Error, RtpDoRequest, RtpPayment, SimplePay};

pub async fn send(simplepay: &SimplePay) -> Result<(), Error> {
    let request = RtpDoRequest::new(
        Currency::Huf,
        [
            RtpPayment::new("RTP-003", 1000, "a@example.com", "Customer A")
                .additional_info("Membership fee")
                .customer_bank_account("002000041111111111111111"),
            RtpPayment::new("RTP-004", 2000, "b@example.com", "Customer B"),
        ],
    )
    .package_ref("PACKAGE-2026-12");

    simplepay.rtp().do_payments(&request).await?;

    Ok(())
}
```

`package_ref` identifies the batch in your system; the package generates one when you set none. A payment without a `deadline` is due in thirty days. A payment also takes `items`, `shipping_cost`, `discount`, `invoice` and `delivery`.

## Query

`rtp().query()` looks for payment requests by one of five things, and can narrow the result:

```rust
use netipar_simplepay::{Currency, Error, RtpQuery, SimplePay};

pub async fn examples(simplepay: &SimplePay) -> Result<(), Error> {
    let rtp = simplepay.rtp();

    rtp.query(Currency::Huf, &RtpQuery::transaction("168867693")).await?;
    rtp.query(Currency::Huf, &RtpQuery::order_ref("RTP-001").detailed(true)).await?;
    rtp.query(Currency::Huf, &RtpQuery::package("PACKAGE-2026-12")).await?;

    // Every payment request sent to a customer in a period, with the refunds.
    rtp.query(
        Currency::Huf,
        &RtpQuery::customer_email("customer@example.com")
            .from("2026-12-01T00:00:00+01:00")
            .until("2026-12-31T23:59:59+01:00")
            .refunds(true),
    )
    .await?;

    rtp.query(Currency::Huf, &RtpQuery::customer_bank_account("002000041111111111111111")).await?;

    Ok(())
}
```

## Refund

`rtp().refund()` gives back all or part of a paid request, as a bank transfer to the customer. SimplePay accepts it once the customer's transfer arrived, so a refund started right after the payment finished can still fail.

```rust
use netipar_simplepay::{Currency, Error, RtpRefundRequest, SimplePay};

pub async fn refund(simplepay: &SimplePay) -> Result<(), Error> {
    simplepay
        .rtp()
        .refund(&RtpRefundRequest::new(Currency::Huf, "102264132", 15, 25))
        .await?;

    Ok(())
}
```

The arguments are the currency, the transaction's SimplePay identifier, the amount to give back, and the amount the payment request was started with. SimplePay refuses a refund without the last one, with the error code `5020`.

`RtpRefundRequest::for_order(currency, order_ref, amount, original_total)` names the transaction by your order reference instead of its identifier.

## Reverse

`rtp().reverse()` withdraws a payment request the customer hasn't paid yet. If the customer pays after it, SimplePay transfers the amount back.

```rust
use netipar_simplepay::{Currency, Error, RtpRef, SimplePay};

pub async fn reverse(simplepay: &SimplePay) -> Result<(), Error> {
    simplepay
        .rtp()
        .reverse(Currency::Huf, RtpRef::Transaction("102264204".to_owned()))
        .await?;

    Ok(())
}
```

`RtpRef::OrderRef` names the request by your order reference instead. A reversed request has the `REVERSED` status.

SimplePay reverses one request at a time. To withdraw a batch, read its requests with `RtpQuery::package` and reverse each.

## Notes

- `query`, `refund`, `reverse` and `do_payments` return SimplePay's response as it is, as a `serde_json::Value`.
- A request's `Debug` output and the request log hide the customer's bank account number.
- Naming a refund or a reversal by the order reference comes from the official SDK samples; SimplePay's documentation only describes the transaction identifier. Both work in SimplePay's sandbox.
