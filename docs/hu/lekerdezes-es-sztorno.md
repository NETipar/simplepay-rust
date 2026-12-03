# Lekérdezés, visszatérítés és megszakítás

Mit tehetsz egy tranzakcióval az indítása után: lekérdezheted, lezárhatsz egy kétlépcsős fizetést, visszatérítheted vagy megszakíthatod.

A `query`, a `status` és a `cancel` a tranzakció SimplePay-azonosítóját (szám) vagy a rendelési hivatkozásodat (szöveg) várja.

## Tranzakció lekérdezése

A `query()` a tranzakciót a részleteivel együtt olvassa be.

```rust
use netipar_simplepay::{Currency, Error, PaymentStatus, SimplePay};

pub async fn is_paid(simplepay: &SimplePay, transaction_id: u64) -> Result<bool, Error> {
    let transaction = simplepay.payment().query(Currency::Huf, transaction_id).await?;

    Ok(transaction.status == PaymentStatus::Finished)
}
```

A válaszban ott van a `transaction_id`, az `order_ref`, a `status`, a `total`, a `currency`, a `merchant`, és ha a SimplePay elküldi: a `remaining_total` (a visszatérítések után megmaradt összeg), a `payment_date`, a `finish_date` és a `method` (például `CARD`).

Ha a lekérdezés nem talál tranzakciót, `Error::TransactionNotFound` hibával tér vissza.

## Tranzakció állapotának ellenőrzése

A `status()` csak egy tranzakció aktuális állapotát olvassa be. Könnyebb a `query()` hívásnál, ezért pollozáshoz ezt használd, a `query()`-t pedig akkor, ha az összegek, a dátumok vagy a fizetési mód is kell.

```rust
use netipar_simplepay::{Currency, Error, PaymentStatus, SimplePay};

pub async fn poll(simplepay: &SimplePay) -> Result<(), Error> {
    let status = simplepay.payment().status(Currency::Huf, "ORDER-123").await?;

    if status.end_state && status.status == PaymentStatus::Finished {
        // Fulfil the order.
    }

    Ok(())
}
```

Az `end_state` akkor `true`, ha az állapot végleges, és már nem változik.

## Kétlépcsős fizetés lezárása

A `.two_step(true)` beállítással indított fizetés csak zárolja az összegét. A `finish()` az egészet vagy egy részét terheli; a maradékot a SimplePay feloldja.

```rust
use netipar_simplepay::{Currency, Error, FinishRequest, FinishResponse, SimplePay};

pub async fn capture(simplepay: &SimplePay, transaction_id: u64) -> Result<FinishResponse, Error> {
    // Charges 20 000 of the 25 400 forints the payment reserved.
    let request = FinishRequest::new(Currency::Huf, transaction_id, "ORDER-123", 20_000, 25_400);

    simplepay.payment().finish(&request).await
}
```

Az argumentumok: a pénznem, a tranzakcióazonosító, a rendelési hivatkozás, a terhelendő összeg és a fizetés által zárolt összeg. A válasz `total` mezője a terhelt összeg.

A `0` összeg semmit nem terhel, és a teljes zárolást feloldja.

## Visszatérítés

A `refund()` a fizetés egészét vagy egy részét adja vissza. Több részleges visszatérítés is követheti egymást, amíg el nem érik a kifizetett összeget.

```rust
use netipar_simplepay::{Currency, Error, RefundRequest, SimplePay};

pub async fn refund(simplepay: &SimplePay, transaction_id: u64) -> Result<(), Error> {
    let response = simplepay
        .payment()
        .refund(&RefundRequest::new(Currency::Huf, transaction_id, "ORDER-123", 1000))
        .await?;

    println!("{} is left of the payment", response.remaining_total);

    Ok(())
}
```

A csak engedélyezett (még le nem zárt) kétlépcsős fizetés nem téríthető vissza: előbb zárd le, vagy `0` összegű lezárással oldd fel a zárolását.

## Tranzakció megszakítása

A `cancel()` olyan tranzakciót szakít meg, amely még `INIT` állapotban van: a vásárló még nem kezdett el fizetni. Ha a fizetés már folyamatban van, a SimplePay elutasítja. A SimplePay válaszát változatlanul adja vissza `serde_json::Value`-ként.

```rust
use netipar_simplepay::{Currency, Error, SimplePay};

pub async fn cancel(simplepay: &SimplePay) -> Result<(), Error> {
    simplepay.payment().cancel(Currency::Huf, "ORDER-124").await?;

    Ok(())
}
```

## Egy jellemző folyamat

1. Indítsd el a fizetést, és a tranzakcióazonosítót tárold el a rendelés mellett.
2. Irányítsd a vásárlót a fizetőoldalra.
3. Amikor megérkezik az [IPN](ipn-webhook.md), vagy egy `status()` hívás végleges állapotot mutat, teljesítsd a rendelést.
4. A kétlépcsős fizetést szállításkor zárd le, vagy ha nem szállítasz, `0` összeggel oldd fel a zárolást.
5. Ha a vásárló visszaküldi az árut, térítsd vissza a fizetést egészben vagy részben.

Minden hívás `netipar_simplepay::Error` hibával tér vissza; lásd [Hibakódok](hibakodok.md).
