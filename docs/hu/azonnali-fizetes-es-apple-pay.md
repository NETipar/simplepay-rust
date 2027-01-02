# Azonnali fizetés és Apple Pay

## Azonnali fizetés (EAM, qvik)

A `payment().start_eam()` azonnali fizetést indít, amelyet a vásárló a banki alkalmazásában hagy jóvá. A SimplePay válaszát változatlanul adja vissza `serde_json::Value`-ként.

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

Az `eam_type` megmondja, hogyan indítja a vásárló a fizetést:

- `1`: QR-kód (ez az alapérték)
- `2`: deeplink
- `3`: NFC
- `4`: QR-kód és deeplink
- `5`: QR-kód és NFC
- `6`: deeplink és NFC
- `7`: mindhárom

A kérés a [fizetésindítás](fizetes-inditas.md) opcionális mezőit is ismeri: `invoice`, `delivery`, `items`, `customer`, `shipping_cost`, `discount`, `two_step`, `urls`, `may_select_email`, `may_select_invoice` és `may_select_delivery`.

```rust
use netipar_simplepay::{Address, Currency, EamStartRequest};

let request = EamStartRequest::new(Currency::Huf, 3000, "ORDER-EAM-2", "customer@example.com", "https://example.com/simplepay/back")
    .invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"))
    .delivery(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"))
    .shipping_cost(500)
    .two_step(false);
```

A még `INIT` állapotú tranzakció megszakítható a `payment().cancel()` hívással; lásd [Lekérdezés, visszatérítés és megszakítás](lekerdezes-es-sztorno.md). A SimplePay sandboxában az elindított azonnali fizetés rögtön `INPAYMENT` állapotú, és a megszakítást a rendszer elutasítja.

## Apple Pay a saját fizetési oldalon

Az Apple Pay két hívásból áll: az egyik munkamenetet indít a regisztrált domainedhez, a másik azzal a tokennel zárja le a fizetést, amelyet az Apple Pay adott az oldalnak.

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

Az `ApplePayStartRequest::new` utolsó argumentuma az a teljes domainnév, amelyet a SimplePay-nél Apple Pay-hez regisztráltál. Az `ApplePayDoRequest` tokenje `applePayToken` néven megy el; a kérés `Debug` kimenete és a kérésnapló kitakarja.

A munkamenetnek `invoice`, `delivery`, `items`, `customer`, `shipping_cost`, `discount` és `three_ds_req_auth_method` is megadható, ugyanazzal a jelentéssel, mint a [fizetésindításnál](fizetes-inditas.md):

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

A Google Pay-ről lásd: [Google Pay a saját fizetési oldalon](google-pay.md).
