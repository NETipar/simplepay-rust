# Card data on your own page

`auto_payment().auto()` charges card data your own page collected, without the SimplePay payment page. Your application then handles card data, so SimplePay requires it to have audited PCI DSS compliance.

The call goes to SimplePay's endpoint for card data, which has a host of its own; see [Configuration](configuration.md).

## Charging a card

```rust
use netipar_simplepay::{
    AutoPaymentRequest, BrowserData, CardData, Currency, Error, SimplePay, TransactionType,
};

pub async fn charge(simplepay: &SimplePay, card: CardData, browser: BrowserData) -> Result<(), Error> {
    let request = AutoPaymentRequest::new(
        Currency::Huf,
        1500,
        "ORDER-125",
        "customer@example.com",
        card,
        TransactionType::Cit,
    )
    .browser(browser)
    .url("https://example.com/simplepay/back")
    .three_ds_req_auth_method("02")
    .language("HU");

    simplepay.auto_payment().auto(&request).await?;

    Ok(())
}
```

The call returns SimplePay's response as it is, as a `serde_json::Value`.

`CardData::new(number, expiry, cvc)` holds the card, and `.holder(name)` adds the cardholder's name. Its `Debug` output hides everything but the holder, and the request log masks the number, the expiry and the verification code.

## 3DS

A customer-initiated payment (`TransactionType::Cit`) needs the customer's browser data for the card issuer's 3DS check; see [Card storage](card-storage.md#browser-data-for-3ds). When the issuer asks for a challenge, the call fails with error code `3004` and the error's body carries the `redirectUrl`; after the challenge SimplePay sends the customer to the request's `url`.

When your own system ran a 3D Secure check before the payment (with its own MPI), attach its result:

```rust
use netipar_simplepay::{AutoPaymentRequest, CardData, Currency, ThreeDsExternal, TransactionType};

let request = AutoPaymentRequest::new(
    Currency::Huf,
    1500,
    "ORDER-126",
    "customer@example.com",
    CardData::new("4908366099900425", "0130", "123"),
    TransactionType::Cit,
)
.three_ds_external(ThreeDsExternal::new("01234567980123456789", "01", "ABCDEF"));
```

The arguments are the `xid` (the identifier generated for the authentication request), the `eci` (the security level of the transaction) and the `cavv` (the cryptogram that proves the authentication or its attempt).

## Optional fields

The request also takes `customer`, `invoice`, `delivery`, `items`, `shipping_cost` and `discount`, as a [normal payment](payment-start.md) does.

`.pocket("09")` names the pocket of an OTP SZÉP card. SimplePay recognises a SZÉP card by its number and no longer needs the pocket; it only accepts `09`.
