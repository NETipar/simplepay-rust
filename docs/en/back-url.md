# Back URL

After the payment page SimplePay sends the customer back to the `url` of the request, in the browser. The package registers a route for it, verifies what SimplePay appended, and lets your application decide what the customer sees.

The back URL says what happened on the payment page, not whether the money arrived. Fulfil the order when the [IPN](ipn-webhook.md) arrives, or after a `status` or `query` call.

## The route

The provider registers `GET /simplepay/back` in the `web` group. Link to it by its handler when you start a payment:

```rust
use laravel::prelude::*;
use netipar_simplepay::{Currency, PaymentRequest};

pub fn request() -> laravel::Result<PaymentRequest> {
    Ok(PaymentRequest::new(
        Currency::Huf,
        2500,
        "ORDER-123",
        "customer@example.com",
        "HU",
        route!(netipar_simplepay::back)?,
    ))
}
```

SimplePay appends two query parameters: `r`, the Base64 encoded result, and `s`, its signature. The route verifies them, and answers parameters that are missing or don't verify with `400`.

## Deciding what the customer sees

The route hands the verified result to a `BackResponder`. The package registers one that redirects to `/`; register your own in `with_services`:

```rust
use laravel::prelude::*;
use netipar_simplepay::{BackEvent, BackResponder, BackResponse, SimplePayServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .with_services(|services| {
        services.instance(BackResponder::new(
            async |_request: Request, back: BackResponse| match back.event {
                BackEvent::Success => Redirect::to(format!("/orders/{}/thanks", back.order_ref)),
                BackEvent::Pending => Redirect::to(format!("/orders/{}/pending", back.order_ref)),
                _ => Redirect::to(format!("/orders/{}/retry", back.order_ref)),
            },
        ));
    })
    .create();
# let _ = app;
```

The function receives the request and the result, and returns anything that is a response: a redirect, a view, or a `laravel::Result` of one.

## The result

- `event`: what happened on the payment page.
- `transaction_id`: the SimplePay transaction identifier.
- `order_ref`: your order reference.
- `merchant`: the merchant account.
- `total`: the amount, when SimplePay sends it.

## The events

- `BackEvent::Success`: the payment succeeded.
- `BackEvent::Fail`: the payment failed.
- `BackEvent::Cancel`: the customer cancelled the payment.
- `BackEvent::Timeout`: the payment timed out.
- `BackEvent::Pending`: Request to Pay only: the customer gave a bank account, and the transfer hasn't arrived yet.
- `BackEvent::Unknown`: an event the package doesn't know yet, with its text.

`BackEvent` can get new variants, so a `match` over it needs a catch-all arm.

## A route of your own

When a request uses [a URL for each outcome](payment-start.md#a-url-for-each-outcome), those pages receive `r` and `s` too. `payment().handle_back(r, s)` verifies them:

```rust
use netipar_simplepay::{BackResponse, Error, SimplePay};

pub fn read(simplepay: &SimplePay, r: &str, s: &str) -> Result<BackResponse, Error> {
    simplepay.payment().handle_back(r, s)
}
```
