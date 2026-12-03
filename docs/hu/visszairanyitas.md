# Visszairányítás (back URL)

A fizetőoldal után a SimplePay a böngészőben visszaküldi a vásárlót a kérés `url` címére. A csomag route-ot regisztrál hozzá, ellenőrzi, amit a SimplePay hozzáfűzött, és az alkalmazásodra bízza, mit lát a vásárló.

A back URL azt mondja meg, mi történt a fizetőoldalon, nem azt, hogy a pénz megérkezett-e. A rendelést akkor teljesítsd, amikor megérkezik az [IPN](ipn-webhook.md), vagy egy `status`, illetve `query` hívás után.

## A route

A provider a `web` csoportban regisztrálja a `GET /simplepay/back` útvonalat. Fizetés indításakor a handlere alapján hivatkozz rá:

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

A SimplePay két lekérdezési paramétert fűz a címhez: az `r` a Base64-kódolt eredmény, az `s` az aláírása. A route ellenőrzi őket, és a hiányzó vagy nem ellenőrizhető paraméterre `400`-zal válaszol.

## Mit lásson a vásárló

A route az ellenőrzött eredményt egy `BackResponder`-nek adja át. A csomag olyat regisztrál, amely a `/` címre irányít; a sajátodat a `with_services`-ben regisztrálod:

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

A függvény megkapja a kérést és az eredményt, és bármit visszaadhat, ami válasz: átirányítást, nézetet, vagy ezek `laravel::Result`-ját.

## Az eredmény

- `event`: mi történt a fizetőoldalon.
- `transaction_id`: a SimplePay-tranzakcióazonosító.
- `order_ref`: a rendelési hivatkozásod.
- `merchant`: a kereskedői fiók.
- `total`: az összeg, ha a SimplePay elküldi.

## Az események

- `BackEvent::Success`: a fizetés sikeres.
- `BackEvent::Fail`: a fizetés sikertelen.
- `BackEvent::Cancel`: a vásárló megszakította a fizetést.
- `BackEvent::Timeout`: a fizetés időtúllépéssel zárult.
- `BackEvent::Pending`: csak Request to Pay esetén: a vásárló megadta a bankszámláját, de az utalás még nem érkezett meg.
- `BackEvent::Unknown`: olyan esemény, amelyet a csomag még nem ismer, a szövegével együtt.

A `BackEvent` később új változatokat kaphat, ezért a `match`-be kell egy mindent elkapó ág.

## Saját route

Ha egy kérés [külön címet használ minden kimenetelhez](fizetes-inditas.md#külön-cím-minden-kimenetelhez), azok az oldalak is megkapják az `r` és az `s` paramétert. A `payment().handle_back(r, s)` ellenőrzi őket:

```rust
use netipar_simplepay::{BackResponse, Error, SimplePay};

pub fn read(simplepay: &SimplePay, r: &str, s: &str) -> Result<BackResponse, Error> {
    simplepay.payment().handle_back(r, s)
}
```
