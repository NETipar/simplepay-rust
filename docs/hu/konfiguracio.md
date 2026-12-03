# Konfiguráció

A service provider az alkalmazás indulásakor a környezetből olvassa fel a csomag beállításait. Nincs publikálandó konfigurációs fájl: egy beállítást az alkalmazás `with_config` callbackjében írsz felül.

## A provider regisztrálása

```rust
use laravel::Application;
use netipar_simplepay::SimplePayServiceProvider;

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .create();
# assert!(app.config().section::<netipar_simplepay::SimplePayConfig>().sandbox);
```

## Környezeti változók

A változónevek megegyeznek a PHP-csomagéval, így a meglévő `.env` tovább működik.

```env
SIMPLEPAY_SANDBOX=true
SIMPLEPAY_HUF_MERCHANT=your_huf_merchant_id
SIMPLEPAY_HUF_SECRET_KEY=your_huf_secret_key
SIMPLEPAY_EUR_MERCHANT=your_eur_merchant_id
SIMPLEPAY_EUR_SECRET_KEY=your_eur_secret_key
SIMPLEPAY_TIMEOUT=600
SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID=your_google_pay_merchant_id
SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME="Your Shop"
```

- `SIMPLEPAY_SANDBOX`: az API-hívások a SimplePay sandboxába mennek-e. Alapértéke `true`; éles környezetben állítsd `false`-ra.
- `SIMPLEPAY_HUF_MERCHANT`, `SIMPLEPAY_HUF_SECRET_KEY`: a forintos kereskedői fiók. Az `EUR` és az `USD` ugyanilyen változópárt kap.
- `SIMPLEPAY_TIMEOUT`: hány másodpercig marad nyitva egy elindított fizetés. Alapértéke `600`.
- `SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID`, `SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME`: csak a [saját fizetési oldalon megjelenő Google Pay](google-pay.md) esetén kell.

A hibás érték, például a `SIMPLEPAY_TIMEOUT=soon`, megállítja az alkalmazás indulását, és megnevezi a változót.

## Pénznemenként külön kereskedői fiók

A SimplePay minden pénznemhez külön kereskedői fiókot ad. Csak azokat a pénznemeket állítsd be, amelyeket elfogadsz: egy pénznem csak akkor kap fiókot, ha mindkét változója be van állítva. Ha egy hívás olyan pénznemben indul, amelyhez nincs fiók, `Error::MerchantNotConfigured` hibával áll meg, mielőtt bármi elmenne.

## Beállítások felülírása kódból

A `with_config` azután fut, hogy a provider felolvasta a környezetet, így egyes beállításokat külön is módosíthat:

```rust
use std::time::Duration;

use laravel::Application;
use netipar_simplepay::{Currency, Merchant, SimplePayConfig, SimplePayServiceProvider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(SimplePayServiceProvider);
    })
    .with_config(|config, _| {
        let simplepay = config.section_mut::<SimplePayConfig>();

        simplepay.sandbox = false;
        simplepay.timeout = Duration::from_secs(15 * 60);
        simplepay
            .merchants
            .insert(Currency::Huf, Merchant::new("MERCHANT_ID", "secret-key"));
    })
    .create();
# let config = app.config().section::<SimplePayConfig>();
# assert_eq!(config.api_url(), "https://secure.simplepay.hu/payment");
# assert_eq!(config.merchant(Currency::Huf).unwrap().id, "MERCHANT_ID");
```

A konfiguráció `Debug` kimenete kitakarja a titkos kulcsokat.

## Sandbox mód

A csomag a `sandbox` beállítás alapján választ API-címet:

- Sandbox: `https://sandbox.simplepay.hu/payment`, kártyaadathoz `https://sandbox.simplepay.hu`.
- Éles: `https://secure.simplepay.hu/payment`, kártyaadathoz `https://securepay.simplepay.hu`.

Ezeket a címeket ritkán kell módosítani. A `SimplePayConfig::api` tárolja őket, arra az esetre, ha egy teszt helyettesítő szerverre irányítaná a csomagot.

## Naplózás

A kliens minden kérésről és válaszról `debug` eseményt ír a `netipar_simplepay` tracing-targetre. Ilyen naplózási szinttel kapcsolhatod be:

```env
LOG_LEVEL=info,netipar_simplepay=debug
```

A kártyaszám, a lejárat, az ellenőrző kód, a kártyatitok, a tokenek, a külső 3DS-ellenőrzés adatai és a bankszámlaszám soha nem kerül a naplóba: a helyükön `[masked]` áll.

## Eltérések a PHP-csomagtól

- Nincs konfigurációs fájl és nincs `vendor:publish` lépés.
- A `SIMPLEPAY_LOG_CHANNEL` változót a csomag nem olvassa: a naplózás a fentiek szerint a `tracing`-en át megy.
- A `SIMPLEPAY_BACK_URL` és a `SIMPLEPAY_AUTO_CHALLENGE` változót a csomag nem olvassa. Egy fizetés azt az `url`-t használja, amelyet a kérésben átadsz, a 3DS challenge-et pedig az alkalmazásod kezeli; lásd [Hibakódok](hibakodok.md).
