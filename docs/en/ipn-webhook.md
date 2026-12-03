# IPN webhook

SimplePay sends an IPN (Instant Payment Notification) to your application when a transaction's status changes. The package registers the route that receives it, verifies it, and dispatches events you listen to.

The IPN is the authoritative source of a payment's outcome. Update your order from it, not from the [back URL](back-url.md).

## The route

The provider registers `POST /simplepay/ipn`. Set its public URL in SimplePay's merchant control panel, under the technical data of every merchant account. The URL has to be reachable from the internet, without a password or a redirect in the way.

The route has no session and no CSRF protection. It verifies SimplePay's signature over the body as it arrived, and answers an IPN that doesn't verify with `401`.

## Listening to events

```rust
use laravel::Application;
use laravel::event::Event;
use netipar_simplepay::{PaymentFailed, PaymentSucceeded, SimplePayServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .with_events(|events, _| {
        events.listen(async |event: Event<PaymentSucceeded>| {
            println!("order {} is paid", event.ipn.order_ref);
        });

        events.listen(async |event: Event<PaymentFailed>| {
            println!("order {} failed", event.ipn.order_ref);
        });
    })
    .create();
# let _ = app;
```

## The events

A verified IPN dispatches `IpnReceived`, then the event of its status:

- `PaymentSucceeded`: the payment succeeded (`FINISHED`).
- `PaymentAuthorized`: a two-step payment was authorized (`AUTHORIZED`).
- `PaymentFailed`: the authorization failed (`NOTAUTHORIZED`).
- `PaymentCancelled`: the payment was cancelled (`CANCELLED`).
- `PaymentTimedOut`: the payment timed out (`TIMEOUT`).
- `PaymentRefunded`: the payment was refunded (`REFUND`).

An IPN with another status only dispatches `IpnReceived`. A status the package doesn't know yet arrives as `PaymentStatus::Unknown`, and the IPN is still acknowledged.

## The notification

Every event carries the notification in `ipn`:

- `order_ref`: your order reference.
- `transaction_id`: the SimplePay transaction identifier.
- `status`: the new status.
- `method`: how the customer paid, such as `CARD`.
- `merchant`: the merchant account.
- `payment_date`, `finish_date`: when the customer paid and when the transaction finished.
- `currency`, `total`: when SimplePay sends them.
- `card_mask`, `expiry`: the masked card number and the card's expiry, when the payment registered a card; see [Card storage](card-storage.md).

## One listener for every IPN

```rust
use laravel::event::Event;
use netipar_simplepay::{IpnReceived, PaymentStatus};

pub async fn record(event: Event<IpnReceived>) {
    match &event.ipn.status {
        PaymentStatus::Finished => println!("{} is paid", event.ipn.order_ref),
        status => println!("{} is now {status}", event.ipn.order_ref),
    }
}
```

Register it with `events.listen(record)`.

## What to keep in mind

- SimplePay waits 20 seconds for the acknowledgement. The route acknowledges an IPN only after the listeners ran, so do long work in a queued job.
- When a listener fails, the route fails too, and SimplePay sends the IPN again: after 5, 10, 15, 30 and 45 minutes, then hours and days later. Make your listeners safe to run twice.
- SimplePay may send the IPN before or after the customer arrives back.

## A route of your own

`payment().handle_ipn(body, signature)` verifies and reads an IPN in a route of your own. `body` is the request body exactly as it arrived, and `signature` is the value of its `Signature` header.

```rust
use netipar_simplepay::{Error, IpnMessage, SimplePay};

pub fn read(simplepay: &SimplePay, body: &[u8], signature: &str) -> Result<IpnMessage, Error> {
    simplepay.payment().handle_ipn(body, signature)
}
```

SimplePay expects the acknowledgement to be the body it sent with a `receiveDate` field added, signed in the `Signature` header. The package's route does that for you.
