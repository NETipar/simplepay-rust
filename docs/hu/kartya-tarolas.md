# Kártyatárolás: OneClick és recurring fizetés

A SimplePay el tudja tárolni a vásárló kártyáját későbbi fizetésekhez:

- **OneClick**: a vásárló a tárolt kártyával fizet, az adatait nem kell újra megadnia.
- **Recurring**: a vásárló jelenléte nélkül terheled a kártyát, a SimplePay-től kapott tokenekkel.

A kártyáját elmentő vásárlónak az alkalmazásod regisztrált felhasználójának kell lennie.

## A kártya eltárolása

A kártyát egy normál fizetés tárolja el, amely ezt kéri. A vásárló a megszokott módon fizet a SimplePay fizetőoldalán.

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

- `card_secret`: az a titok, amelyet a vásárló a kártya eltárolásakor ad meg. Minden OneClick fizetésnél kérd el újra a vásárlótól.
- `Recurring::new(times, until, max_amount)`: a `times` azt adja meg, hányszor szeretnéd terhelni a kártyát, a SimplePay ennyi tokent generál; az `until` a tokenek lejárata; a `max_amount` a tokennel indítható fizetés legnagyobb összege.

A recurring regisztráció indítási válasza a `tokens` mezőben hozza a tokeneket. Tárold el őket: akkor válnak használhatóvá, amikor a fizetés sikeres lett. A OneClick regisztráció kártyáját ennek a fizetésnek a tranzakcióazonosítója azonosítja.

Az `.only_card_reg(true)` olyan fizetést jelöl, amelynek egyetlen célja a kártya regisztrálása: az összegét nem fogod terhelni.

A regisztráció [IPN-je](ipn-webhook.md) hozza a maszkolt kártyaszámot (`card_mask`) és a kártya lejáratát (`expiry`).

## OneClick fizetés

A `card_storage().do_payment()` egy tárolt kártyát terhel.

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

Az argumentumok: a pénznem, a kártya azonosítója, a rendelési hivatkozásod, az összeg, a vásárló e-mail-címe és az a cím, ahová a SimplePay a 3DS challenge után visszairányítja a vásárlót.

### Böngészőadatok a 3DS-hez

A OneClick fizetést a vásárló indítja, ezért a kártyakibocsátó 3DS-ellenőrzéséhez kellenek a vásárló böngészőadatai. A fizetési oldalon gyűjtsd össze a `navigator.language`, a `screen.colorDepth`, a `screen.height`, a `screen.width` és a `new Date().getTimezoneOffset()` értékét, a szerveren pedig add hozzá a kérés `Accept` és `User-Agent` fejlécét és a vásárló IP-címét:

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

Ha a kártyakibocsátó 3DS challenge-et kér, a hívás `3004`-es hibakóddal áll meg, és a hiba törzse hozza azt a címet, ahová a vásárlót irányítanod kell:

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

A challenge után a SimplePay a kérés `url` címére küldi a vásárlót.

## Recurring fizetés

A `card_storage().do_recurring()` egy recurring regisztráció tokenjét terheli.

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

A tranzakció típusa megmondja, ki indítja a fizetést:

- `TransactionType::Cit`: a vásárló indítja; a vásárló jelen van, és azonosításra kérhetik.
- `TransactionType::Mit`: a kereskedő indítja; a vásárló nélkül terheled a kártyát.
- `TransactionType::Rec`: recurring; a legacy recurring fizetés használja.

## Legacy regisztráció

A SimplePay kártyatárolási dokumentációja legacy kártyaregisztrációt is leír. A csomag elküldi a kapcsolóit:

- `.legacy_card_register(true)` az indításnál: egyszeri fizetésekhez, amelyeket később a vásárlóval vagy nélküle indítasz.
- `.legacy_recurring(true)` az indításnál: rendszeresen ismétlődő fizetésekhez. Az ilyen kártyával indított `do_payment` is elküldi a `.legacy_recurring(true)` kapcsolót.

## Kártyák és tokenek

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

Ezek a hívások a SimplePay válaszát változatlanul adják vissza `serde_json::Value`-ként.

## Egy jellemző előfizetés

1. Indíts fizetést `recurring` beállítással, és tárold el a válasz tokenjeit.
2. Amikor az IPN sikert jelez, jelöld a tokeneket használhatónak.
3. Minden számlázási időszakban terhelj egy tokent a `do_recurring` hívással.
4. Amikor az előfizetés véget ér, a megmaradt tokeneket érvénytelenítsd a `token_cancel` hívással.

A kérések `Debug` kimenete kitakarja a kártyatitkot és a tokent.
