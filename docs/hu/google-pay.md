# Google Pay a saját fizetési oldalon

A vásárlók a SimplePay fizetőoldalán eddig is fizethettek Google Pay-jel (`PaymentMethod::Card`). Ez az útmutató a kereskedői oldali folyamatot írja le: a Google Pay gomb a saját fizetési oldaladon van, a backended pedig a SimplePay-en át terheli a Google Pay tokent.

A folyamat a SimplePay Google Pay dokumentációját és a hivatalos PHP SDK `dogooglepay.php` mintáját követi.

## Előfeltételek

- A SimplePay kereskedői fiókodon engedélyezve van a Google Pay.
- Van Google Pay kereskedői azonosítód a Google Pay & Wallet Console-ból, és a Google jóváhagyta a weboldaladat (HTTPS-domain, képernyőképek a fizetési oldalról). A kereskedői azonosítót, a domaint és a képernyőképeket küldd el a SimplePay ügyfélszolgálatának.
- A fizetési oldal megfelel a Google Pay [arculati irányelveinek](https://developers.google.com/pay/api/web/guides/brand-guidelines) és az [integrációs ellenőrzőlistának](https://developers.google.com/pay/api/web/guides/test-and-deploy/integration-checklist).

## Konfiguráció

```env
SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID=your_google_pay_merchant_id
SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME="Your Shop"
```

A csomag a pénznem SimplePay kereskedői fiókját használja, mint bármely más fizetésnél.

## A folyamat

1. A fizetési oldal a `google_pay_config()` értékeivel jeleníti meg a Google Pay gombot.
2. Miután a vásárló a Google Pay felületén jóváhagyta a fizetést, az oldal a Base64-kódolt Google Pay tokent elküldi a backendednek.
3. A backended meghívja a `do_google_pay()` metódust, és az eredményt visszaadja az oldalnak.
4. 3DS challenge nélkül a vásárló a fizetési oldalon marad, a SimplePay nem irányít vissza. Az eredményt az oldalon mutasd meg.
5. Ha a kártyakibocsátó 3DS challenge-et kér, a válaszban ott a `redirect_url`: oda irányítsd a böngészőt. A challenge után a SimplePay a kérés `url` címére irányítja vissza a vásárlót az aláírt `r` és `s` paraméterrel, amelyet a csomag [back route-ja](visszairanyitas.md) ellenőriz.
6. A rendelést az [IPN](ipn-webhook.md) vagy egy szerveroldali `status()`, illetve `query()` hívás alapján teljesítsd, soha ne csak a szinkron válasz vagy a visszairányítás alapján.

## Backend

Az összeget, a rendelési hivatkozást és a visszatérési címet a saját adataidból vedd, ne a böngészőből.

```rust
use laravel::container::Inject;
use laravel::prelude::*;
use netipar_simplepay::{Currency, GooglePayButtonConfig, GooglePayDoRequest, SimplePay};

/// The values the checkout page needs to render the button.
pub async fn button(simplepay: Inject<SimplePay>) -> laravel::Result<Json<GooglePayButtonConfig>> {
    Ok(Json(simplepay.payment().google_pay_config(Currency::Huf, 1500)?))
}

/// Charges the token the page posted. `token` is the Base64 encoded Google Pay token.
pub async fn charge(simplepay: &SimplePay, token: &str) -> laravel::Result<Option<String>> {
    let request = GooglePayDoRequest::new(
        Currency::Huf,
        1500,
        "ORDER-GPAY-1",
        "customer@example.com",
        token,
        route!(netipar_simplepay::back)?,
    )
    .three_ds_req_auth_method("02");

    let response = simplepay.payment().do_google_pay(&request).await?;

    // With a 3DS challenge the page sends the browser to this URL; without one it shows the result.
    Ok(response.redirect_url)
}
```

### A kérés mezői

- A pénznem, az összeg, a rendelési hivatkozás és a vásárló e-mail-címe, mint egy normál fizetésnél.
- `google_pay_token`: a Google Pay `paymentMethodData.tokenizationData.token` értéke Base64-kódolva (a böngészőben `btoa()`).
- `url`: ahová a SimplePay a 3DS challenge után küldi a vásárlót.
- `language`: `HU`, ha nem állítod be.
- `transaction_type`: `TransactionType::Cit`, ha nem állítod be.
- `three_ds_req_auth_method`: hogyan regisztrált nálad a vásárló: `01` vendég, `02` nálad regisztrált vásárló, `05` harmadik fél általi belépés.
- `invoice`, `customer`: opcionális számlázási adatok.
- `timeout`: meddig marad nyitva a fizetés, a `SIMPLEPAY_TIMEOUT` helyett.

### A válasz

- `transaction_id`, `order_ref`: a tranzakció és a rendelési hivatkozásod.
- `currency`, `total`: ha a SimplePay visszaadja őket.
- `redirect_url`: csak akkor van értéke, ha 3DS challenge kell; ugyanezt mondja a `requires_challenge()`.

A 3DS challenge (`3004`-es hibakód) itt normál kimenetel, a hívás nem hibával zárul. Minden más hibakód `Error::Api`.

## Frontend

A `GooglePayButtonConfig` ezekre a kulcsokra szerializálódik:

- `gpayMerchantId`, `gpayMerchantName`: a Google Pay beállításaid.
- `gpayEnvironment`: sandboxban `TEST`, egyébként `PRODUCTION`.
- `gateway`: `simplepay`.
- `gatewayMerchantId`: a pénznem SimplePay kereskedői fiókja.
- `paymentType`: `CARD`.
- `total`, `currency`: a Google Pay felületén megjelenő összeg.

Egy minimális oldal a hivatalos minta alapján. A `simplePayTransaction` a gomb konfigurációja, az `authorizationEndpoint` pedig az a route-od, amely a tokent terheli:

```html
<div id="gpay-container"></div>

<script>
    const baseRequest = {
        apiVersion: 2,
        apiVersionMinor: 0,
        allowedPaymentMethods: [{
            type: simplePayTransaction.paymentType,
            parameters: {
                allowedAuthMethods: ['PAN_ONLY', 'CRYPTOGRAM_3DS'],
                // Add 'AMEX' if your SimplePay contract accepts American Express.
                allowedCardNetworks: ['MASTERCARD', 'VISA'],
            },
            tokenizationSpecification: {
                type: 'PAYMENT_GATEWAY',
                parameters: {
                    gateway: simplePayTransaction.gateway,
                    gatewayMerchantId: simplePayTransaction.gatewayMerchantId,
                },
            },
        }],
        merchantInfo: {
            merchantId: simplePayTransaction.gpayMerchantId,
            merchantName: simplePayTransaction.gpayMerchantName,
        },
    };

    let paymentsClient = null;

    function client() {
        paymentsClient ??= new google.payments.api.PaymentsClient({
            environment: simplePayTransaction.gpayEnvironment,
        });

        return paymentsClient;
    }

    async function onGooglePayLoaded() {
        const { result } = await client().isReadyToPay(baseRequest);

        if (result) {
            document.getElementById('gpay-container')
                .appendChild(client().createButton({ onClick: pay }));
        }
    }

    async function pay() {
        const paymentData = await client().loadPaymentData({
            ...baseRequest,
            transactionInfo: {
                countryCode: 'HU',
                currencyCode: simplePayTransaction.currency,
                totalPriceStatus: 'FINAL',
                totalPrice: simplePayTransaction.total,
            },
        });

        const response = await fetch(authorizationEndpoint, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', 'Accept': 'application/json' },
            body: JSON.stringify({
                googlePayToken: btoa(paymentData.paymentMethodData.tokenizationData.token),
            }),
        });

        const result = await response.json();

        if (result.redirectUrl) {
            // 3DS challenge: SimplePay returns the customer to the request's url afterwards.
            window.location.replace(result.redirectUrl);

            return;
        }

        // No 3DS challenge: show the result here; the order is fulfilled from the IPN.
    }
</script>
<script async src="https://pay.google.com/gp/p/js/pay.js" onload="onGooglePayLoaded()"></script>
```

A `web` csoport route-jához az alkalmazásod CSRF-tokenjét is el kell küldeni a kérésben.

## Tesztelés

Sandboxban a gomb a Google `TEST` környezetében fut. A hivatalos ellenőrzőlista ezek tesztelését kéri:

- sikeres fizetés 3DS nélkül, a fizetési oldalon maradva;
- sikertelen fizetés 3DS nélkül;
- a `3004`-es válasz és az átirányítás a challenge-re;
- sikeres 3DS challenge és a visszatérés az `url` címre;
- sikertelen, megszakított és lejárt 3DS challenge;
- hiányzó vagy érvénytelen `r`, illetve `s` paraméter;
- a visszairányítás és az IPN tetszőleges sorrendben érkezik;
- a vásárló soha nem tér vissza az oldaladra.
