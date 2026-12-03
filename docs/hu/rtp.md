# Request to Pay (RTP)

A Request to Pay során fizetési kérelmet küldesz a vásárlónak, aki a bankja felületén vagy mobilalkalmazásában hagyja jóvá; ezután a bank átutalja az összeget. A kérelem mehet egyedül vagy csomagban.

## Fizetési kérelem indítása

Az `rtp().start()` egy fizetési kérelmet indít, és visszaadja azt a címet, ahová a vásárlót irányítod.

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

Az argumentumok: a pénznem, az összeg, a rendelési hivatkozásod, a vásárló e-mail-címe, az a cím, ahová a SimplePay visszairányítja a vásárlót, és a vásárló neve. Az `additional_info` a banki átutalással megjelenő közlemény.

A vásárlónak a kérelem `deadline` értékéig (ISO 8601 időpont) kell fizetnie. Ha ez nincs megadva, a határidő a kérelem `timeout` értéke mostantól számítva, vagy ha egyik sincs, két óra öt perc, ahogy a hivatalos SDK mintájában.

A kérelem az `invoice`, `delivery`, `items`, `shipping_cost`, `discount`, `language` mezőt és a `may_select_*` kapcsolókat is elfogadja, ahogy a [normál fizetés](fizetes-inditas.md).

### Külön cím minden kimenetelhez

A Request to Pay a kártyás fizetés kimenetelei mellé hoz egy `pending` kimenetelt: a vásárló megadta a bankszámláját, de az utalás még nem érkezett meg.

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

A csomag [back route-ján](visszairanyitas.md) a pending visszairányítás `BackEvent::Pending` eseményként érkezik. A vásárló a banki alkalmazásban is befejezheti a fizetést, és lehet, hogy soha nem tér vissza a böngészőbe, ezért ne a visszairányításra építs: a rendelést az [IPN](ipn-webhook.md) alapján teljesítsd.

## Fizetési kérelmek csomagban

Az `rtp().do_payments()` több fizetési kérelmet küld egyszerre, csomagként.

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

A `package_ref` a te rendszeredben azonosítja a csomagot; ha nem adod meg, a csomag generál egyet. A `deadline` nélküli kérelem harminc nap múlva esedékes. Egy kérelem az `items`, `shipping_cost`, `discount`, `invoice` és `delivery` mezőt is elfogadja.

## Lekérdezés

Az `rtp().query()` ötféle dolog alapján keres fizetési kérelmeket, és szűkítheti az eredményt:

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

## Visszatérítés

Az `rtp().refund()` egy kifizetett kérelem egészét vagy egy részét adja vissza, banki átutalásként a vásárlónak. A SimplePay akkor fogadja be, amikor a vásárló utalása már megérkezett, ezért a fizetés befejezése után közvetlenül indított visszatérítés még sikertelen lehet.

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

Az argumentumok: a pénznem, a tranzakció SimplePay-azonosítója, a visszaadandó összeg, és az az összeg, amellyel a fizetési kérelem indult. Az utolsó nélkül a SimplePay a visszatérítést az `5020`-as hibakóddal utasítja el.

Az `RtpRefundRequest::for_order(currency, order_ref, amount, original_total)` a tranzakciót az azonosítója helyett a rendelési hivatkozásoddal nevezi meg.

## Visszavonás

Az `rtp().reverse()` olyan fizetési kérelmet von vissza, amelyet a vásárló még nem fizetett ki. Ha a vásárló ezután mégis utal, a SimplePay visszautalja az összeget.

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

Az `RtpRef::OrderRef` a kérelmet a rendelési hivatkozásoddal nevezi meg. A visszavont kérelem állapota `REVERSED`.

A SimplePay egyszerre egy kérelmet von vissza. Egy csomag visszavonásához kérdezd le a kérelmeit az `RtpQuery::package`-dzsel, és vond vissza őket egyenként.

## Megjegyzések

- A `query`, a `refund`, a `reverse` és a `do_payments` a SimplePay válaszát változatlanul adja vissza `serde_json::Value`-ként.
- A kérések `Debug` kimenete és a kérésnapló kitakarja a vásárló bankszámlaszámát.
- A visszatérítés és a visszavonás megnevezése rendelési hivatkozással a hivatalos SDK mintáiból származik; a SimplePay dokumentációja csak a tranzakcióazonosítót írja le. A SimplePay sandboxában mindkettő működik.
