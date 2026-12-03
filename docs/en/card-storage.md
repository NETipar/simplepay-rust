# Card storage: OneClick and recurring payments

SimplePay can store a customer's card for later payments:

- **OneClick**: the customer pays with the stored card without typing its data again.
- **Recurring**: you charge the card without the customer, with tokens SimplePay gave you.

The customer who stores a card has to be a registered user of your application.

## Storing the card

A card is stored by a normal payment that asks for it. The customer pays on the SimplePay payment page as usual.

```rust
use netipar_simplepay::{Currency, PaymentRequest, Recurring};

let back = "https://example.com/simplepay/back";

// OneClick: the customer's secret protects the stored card.
let one_click = PaymentRequest::new(Currency::Huf, 2500, "ORDER-123", "customer@example.com", "HU", back)
    .card_secret("the-customers-secret");

// Recurring: ask for 12 tokens, usable until the end of 2027, each for at most 10 000 forints.
let recurring = PaymentRequest::new(Currency::Huf, 9900, "SUB-2027-01", "customer@example.com", "HU", back)
    .recurring(Recurring::new(12, "2027-12-31T00:00:00+02:00", 10_000));
```

- `card_secret`: the secret the customer gives when the card is stored. Ask the customer for it again at every OneClick payment.
- `Recurring::new(times, until, max_amount)`: `times` is how many times you want to charge the card, and SimplePay generates that many tokens; `until` is when the tokens expire; `max_amount` is the most a payment with a token may charge.

The start response of a recurring registration carries the tokens in `tokens`. Store them: they become usable once the payment succeeds. The card of a OneClick registration is identified by the transaction identifier of this payment.

`.only_card_reg(true)` marks a payment whose only purpose is to register the card: you won't charge its amount.

The [IPN](ipn-webhook.md) of a registration carries the masked card number (`card_mask`) and the card's expiry (`expiry`).

## OneClick payment

`card_storage().do_payment()` charges a stored card.

```rust
use netipar_simplepay::{BrowserData, CardStorageDoRequest, Currency, Error, SimplePay};

pub async fn pay(simplepay: &SimplePay, card_id: &str, browser: BrowserData) -> Result<(), Error> {
    let request = CardStorageDoRequest::new(
        Currency::Huf,
        card_id,
        "ORDER-124",
        1500,
        "customer@example.com",
        "https://example.com/simplepay/back",
    )
    .card_secret("the-customers-secret")
    .three_ds_req_auth_method("02")
    .browser(browser);

    simplepay.card_storage().do_payment(&request).await?;

    Ok(())
}
```

The arguments are the currency, the card's identifier, your order reference, the amount, the customer's email address, and the URL where SimplePay sends the customer back after a 3DS challenge.

### Browser data for 3DS

A OneClick payment is customer-initiated, so the card issuer's 3DS check needs the customer's browser data. Collect `navigator.language`, `screen.colorDepth`, `screen.height`, `screen.width` and `new Date().getTimezoneOffset()` on the checkout page, and add the request's `Accept` and `User-Agent` headers and the customer's IP address on the server:

```rust
use netipar_simplepay::BrowserData;

let browser = BrowserData {
    accept: "text/html".to_owned(),
    agent: "Mozilla/5.0".to_owned(),
    ip: Some("203.0.113.10".to_owned()),
    java_enabled: false,
    language: "hu-HU".to_owned(),
    color_depth: 24,
    screen_height: 1080,
    screen_width: 1920,
    time_zone: -120,
};
```

### 3DS challenge

When the card issuer asks for a 3DS challenge, the call fails with error code `3004`, and the error's body carries the URL to send the customer to:

```rust
use netipar_simplepay::{Error, ErrorCode};

/// The URL of the 3DS challenge, when the error is one.
fn challenge_url(error: &Error) -> Option<&str> {
    match error {
        Error::Api(api) if api.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT) => {
            api.body()["redirectUrl"].as_str()
        }
        _ => None,
    }
}
```

After the challenge SimplePay sends the customer to the request's `url`.

## Recurring payment

`card_storage().do_recurring()` charges a token of a recurring registration.

```rust
use netipar_simplepay::{Currency, Error, RecurringRequest, SimplePay, TransactionType};

pub async fn charge(simplepay: &SimplePay, token: &str) -> Result<(), Error> {
    let request = RecurringRequest::new(
        Currency::Huf,
        token,
        "SUB-2027-02",
        9900,
        "customer@example.com",
        "https://example.com/simplepay/back",
        TransactionType::Mit,
    );

    simplepay.card_storage().do_recurring(&request).await?;

    Ok(())
}
```

The transaction type says who starts the payment:

- `TransactionType::Cit`: customer-initiated; the customer is present and may be asked to authenticate.
- `TransactionType::Mit`: merchant-initiated; you charge the card without the customer.
- `TransactionType::Rec`: recurring; the legacy recurring payment uses it.

## Legacy registration

SimplePay's card storage documentation also describes a legacy card registration. The package sends its switches:

- `.legacy_card_register(true)` on the start: for one-off payments you start later, with or without the customer.
- `.legacy_recurring(true)` on the start: for payments that repeat regularly. A `do_payment` with such a card sends `.legacy_recurring(true)` too.

## Cards and tokens

```rust
use netipar_simplepay::{Currency, Error, SimplePay};

pub async fn examples(simplepay: &SimplePay) -> Result<(), Error> {
    let cards = simplepay.card_storage();

    // A stored card, with the payments made with it.
    cards.card_query(Currency::Huf, "502272810", true).await?;

    // Remove a stored card, so it can't be used any more.
    cards.card_cancel(Currency::Huf, "502272810").await?;

    // A recurring token, and its invalidation.
    cards.token_query(Currency::Huf, "SPT-1").await?;
    cards.token_cancel(Currency::Huf, "SPT-1").await?;

    Ok(())
}
```

These calls return SimplePay's response as it is, as a `serde_json::Value`.

## A typical subscription

1. Start a payment with `recurring`, and store the tokens of the response.
2. When the IPN reports success, mark the tokens usable.
3. Charge one token for each billing period with `do_recurring`.
4. When the subscription ends, invalidate the remaining tokens with `token_cancel`.

A request's `Debug` output hides the card secret and the token.
