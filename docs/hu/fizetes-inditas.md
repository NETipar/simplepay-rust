# Fizetés indítása

A `payment().start()` elküldi a fizetést a SimplePay-nek, és visszaadja a fizetőoldal címét, ahová a vásárlót irányítod.

## Alaphasználat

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

A `PaymentRequest::new` argumentumai: a pénznem, az összeg, a saját rendelési hivatkozásod, a vásárló e-mail-címe, a fizetőoldal nyelve és az a cím, ahová a SimplePay visszairányítja a vásárlót. A `route!(netipar_simplepay::back)` a csomag saját [back route-ja](visszairanyitas.md).

Az összegek decimális számok (`netipar_simplepay::Decimal`, a `rust_decimal` újraexportálva). Az egész szám, például a `2500`, magától átalakul; törtet a `Decimal::new(2550, 2)` alakkal adsz meg (25,50).

## A válasz

- `transaction_id`: a tranzakció SimplePay-azonosítója.
- `payment_url`: a fizetőoldal, ahová a vásárlót irányítod.
- `timeout`: mikor jár le a fizetés.
- `tokens`: a kártyaregisztráció recurring tokenjei; lásd [Kártyatárolás](kartya-tarolas.md).

## Kétlépcsős fizetés

A `.two_step(true)` csak zárolja az összeget. Később a `finish()` hívással terheled az egészet vagy egy részét; lásd [Lekérdezés, visszatérítés és megszakítás](lekerdezes-es-sztorno.md). Kétlépcsős kereskedői fiókon a `.two_step(false)` azonnal terheli az összeget.

## Opcionális mezők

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

- `methods`: a vásárló által választható fizetési módok. Ha nem adod meg, a kérés csak a bankkártyát kínálja.
- `timeout`: meddig marad nyitva a fizetés, a `SIMPLEPAY_TIMEOUT` helyett.
- `shipping_cost` és `discount`: az elsőt a SimplePay hozzáadja a fizetendő összeghez, a másodikat levonja belőle.
- `three_ds_req_auth_method`: hogyan regisztrált nálad a vásárló: `01` vendég, `02` nálad regisztrált vásárló, `05` harmadik fél általi belépés.

## Adatok, amelyeket a vásárló a fizetőoldalon ad meg

Ha nem ismered a vásárló e-mail-címét, számlázási adatait vagy szállítási címét, a fizetőoldal elkérheti őket:

```rust
use netipar_simplepay::{Currency, PaymentRequest};

// An empty email address is left out of the request.
let request = PaymentRequest::new(Currency::Huf, 2500, "ORDER-125", "", "HU", "https://example.com/simplepay/back")
    .may_select_email(true)
    .may_select_invoice(true)
    .may_select_delivery(["HU", "AT"]);
```

A `may_select_delivery` azoknak az országoknak a kétbetűs kódját sorolja fel, ahová szállítasz; a vásárló ezek közül választ.

## Külön cím minden kimenetelhez

A SimplePay minden kimenetel után az egyetlen `url` címre küldi vissza a vásárlót. Ha kimenetelenként külön oldalt használnál, add meg az `urls` értékét; ilyenkor a SimplePay az `url`-t figyelmen kívül hagyja.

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

Ezek az oldalak is megkapják az aláírt `r` és `s` paramétert. A `simplepay.payment().handle_back(r, s)` ellenőrzi őket; lásd [Visszairányítás](visszairanyitas.md).

## Fizetés mobilalkalmazásból

A `.mobile_app_back_url("myapp://payment/123")` azt a deeplinket adja meg, ahová a Simple alkalmazás visszaküldi a vásárlót a mobilalkalmazásodba.

## Rendelési hivatkozás újrahasználata

A rendelési hivatkozás a te rendszeredben azonosítja a rendelést. Egy sikertelen tranzakció hivatkozása újra elküldhető az első sikeres fizetésig. Minden indítás új SimplePay-tranzakciót hoz létre, ezért minden próbálkozás tranzakcióazonosítóját tárold el.

## Fizetési módok és pénznemek

- `PaymentMethod::Card`: bankkártya. `PaymentMethod::Wire`: banki átutalás. `PaymentMethod::Eam`: azonnali fizetés; lásd [Azonnali fizetés és Apple Pay](azonnali-fizetes-es-apple-pay.md).
- `Currency::Huf`, `Currency::Eur`, `Currency::Usd`. Mindegyikhez külön kereskedői fiók kell; lásd [Konfiguráció](konfiguracio.md).
