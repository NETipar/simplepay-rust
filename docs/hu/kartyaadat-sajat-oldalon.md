# Kártyaadat a saját oldalon

Az `auto_payment().auto()` a saját oldaladon bekért kártyaadatot terheli, a SimplePay fizetőoldala nélkül. Ilyenkor az alkalmazásod kártyaadatot kezel, ezért a SimplePay auditált PCI DSS megfelelőséget vár el tőle.

A hívás a SimplePay kártyaadatos végpontjára megy, amelynek saját címe van; lásd [Konfiguráció](konfiguracio.md).

## Kártya terhelése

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

A hívás a SimplePay válaszát változatlanul adja vissza `serde_json::Value`-ként.

A `CardData::new(number, expiry, cvc)` hordozza a kártyát, a `.holder(name)` pedig hozzáadja a kártyabirtokos nevét. A `Debug` kimenete a birtokos nevén kívül mindent kitakar, a kérésnapló pedig maszkolja a kártyaszámot, a lejáratot és az ellenőrző kódot.

## 3DS

A vásárló által indított fizetéshez (`TransactionType::Cit`) a kártyakibocsátó 3DS-ellenőrzése a vásárló böngészőadatait kéri; lásd [Kártyatárolás](kartya-tarolas.md#böngészőadatok-a-3ds-hez). Ha a kibocsátó challenge-et kér, a hívás `3004`-es hibakóddal áll meg, és a hiba törzse hozza a `redirectUrl` címet; a challenge után a SimplePay a kérés `url` címére küldi a vásárlót.

Ha a saját rendszered a fizetés előtt már futtatott 3D Secure ellenőrzést (saját MPI-vel), csatold az eredményét:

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

Az argumentumok: az `xid` (az azonosítási kéréshez generált azonosító), az `eci` (a tranzakció biztonsági szintje) és a `cavv` (az azonosítást vagy annak kísérletét igazoló kriptogram).

## Opcionális mezők

A kérés a `customer`, `invoice`, `delivery`, `items`, `shipping_cost` és `discount` mezőt is elfogadja, ahogy a [normál fizetés](fizetes-inditas.md).

A `.pocket("09")` egy OTP SZÉP-kártya zsebét nevezi meg. A SimplePay a kártyaszámból felismeri a SZÉP-kártyát, a zsebre már nincs szüksége; csak a `09` értéket fogadja el.
