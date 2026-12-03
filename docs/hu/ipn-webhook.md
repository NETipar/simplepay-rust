# IPN webhook

A SimplePay IPN-t (Instant Payment Notification) küld az alkalmazásodnak, amikor egy tranzakció állapota megváltozik. A csomag regisztrálja az ezt fogadó route-ot, ellenőrzi az üzenetet, és eseményeket küld, amelyekre feliratkozhatsz.

A fizetés kimeneteléről az IPN a mérvadó forrás. A rendelésedet ez alapján frissítsd, ne a [visszairányítás](visszairanyitas.md) alapján.

## A route

A provider regisztrálja a `POST /simplepay/ipn` útvonalat. A nyilvános címét a SimplePay kereskedői adminfelületén állítsd be, minden kereskedői fiók technikai adatai között. A címnek az internetről elérhetőnek kell lennie, jelszó és átirányítás nélkül.

A route-on nincs session és nincs CSRF-védelem. A SimplePay aláírását a törzsön ellenőrzi úgy, ahogy az megérkezett, és a nem ellenőrizhető IPN-re `401`-gyel válaszol.

## Feliratkozás az eseményekre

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

## Az események

Az ellenőrzött IPN előbb az `IpnReceived` eseményt váltja ki, utána az állapota eseményét:

- `PaymentSucceeded`: a fizetés sikeres (`FINISHED`).
- `PaymentAuthorized`: egy kétlépcsős fizetés engedélyezve lett (`AUTHORIZED`).
- `PaymentFailed`: az engedélyezés sikertelen (`NOTAUTHORIZED`).
- `PaymentCancelled`: a fizetés megszakadt (`CANCELLED`).
- `PaymentTimedOut`: a fizetés időtúllépéssel zárult (`TIMEOUT`).
- `PaymentRefunded`: a fizetés vissza lett térítve (`REFUND`).

Más állapotú IPN csak az `IpnReceived` eseményt váltja ki. Az az állapot, amelyet a csomag még nem ismer, `PaymentStatus::Unknown` értékként érkezik, és az IPN ilyenkor is nyugtázva lesz.

## Az értesítés

Minden esemény az `ipn` mezőben hordozza az értesítést:

- `order_ref`: a rendelési hivatkozásod.
- `transaction_id`: a SimplePay-tranzakcióazonosító.
- `status`: az új állapot.
- `method`: hogyan fizetett a vásárló, például `CARD`.
- `merchant`: a kereskedői fiók.
- `payment_date`, `finish_date`: mikor fizetett a vásárló, és mikor zárult a tranzakció.
- `currency`, `total`: ha a SimplePay elküldi őket.
- `card_mask`, `expiry`: a maszkolt kártyaszám és a kártya lejárata, ha a fizetés kártyát regisztrált; lásd [Kártyatárolás](kartya-tarolas.md).

## Egy listener minden IPN-re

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

Az `events.listen(record)` hívással regisztrálod.

## Amire figyelj

- A SimplePay 20 másodpercet vár a nyugtázásra. A route csak a listenerek lefutása után nyugtáz, ezért a hosszú munkát sorba állított jobban végezd.
- Ha egy listener hibázik, a route is hibával zárul, és a SimplePay újraküldi az IPN-t: 5, 10, 15, 30 és 45 perc múlva, majd órákkal és napokkal később. A listenerjeid legyenek biztonságosan kétszer is lefuttathatók.
- A SimplePay az IPN-t a vásárló visszaérkezése előtt és után is elküldheti.

## Saját route

A `payment().handle_ipn(body, signature)` egy saját route-ban ellenőrzi és olvassa be az IPN-t. A `body` a kérés törzse pontosan úgy, ahogy megérkezett, a `signature` pedig a `Signature` fejléc értéke.

```rust
use netipar_simplepay::{Error, IpnMessage, SimplePay};

pub fn read(simplepay: &SimplePay, body: &[u8], signature: &str) -> Result<IpnMessage, Error> {
    simplepay.payment().handle_ipn(body, signature)
}
```

A SimplePay azt várja, hogy a nyugtázás az általa küldött törzs legyen egy `receiveDate` mezővel kiegészítve, a `Signature` fejlécben aláírva. A csomag route-ja ezt elvégzi helyetted.
