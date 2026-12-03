# Google Pay on your own checkout page

Customers can already pay with Google Pay on the SimplePay payment page (`PaymentMethod::Card`). This guide covers the merchant-side flow: the Google Pay button sits on your own checkout page, and your backend charges the Google Pay token through SimplePay.

The flow follows SimplePay's Google Pay documentation and the `dogooglepay.php` sample of the official PHP SDK.

## Prerequisites

- Google Pay is enabled for your SimplePay merchant account.
- You have a Google Pay merchant ID from the Google Pay & Wallet Console, and Google has approved your website (HTTPS domain, screenshots of the checkout). Send the merchant ID, the domain and the screenshots to SimplePay support.
- The checkout follows the Google Pay [brand guidelines](https://developers.google.com/pay/api/web/guides/brand-guidelines) and the [integration checklist](https://developers.google.com/pay/api/web/guides/test-and-deploy/integration-checklist).

## Configuration

```env
SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID=your_google_pay_merchant_id
SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME="Your Shop"
```

The SimplePay merchant account of the currency is used, as for any other payment.

## The flow

1. The checkout page renders the Google Pay button with the values of `google_pay_config()`.
2. After the customer approves the payment in the Google Pay sheet, the page posts the Base64 encoded Google Pay token to your backend.
3. Your backend calls `do_google_pay()` and returns the result to the page.
4. Without a 3DS challenge the customer stays on the checkout page, and SimplePay makes no back redirect. Show the result on the page.
5. If the card issuer asks for a 3DS challenge, the response has a `redirect_url`: send the browser there. After the challenge SimplePay redirects the customer to the request's `url` with the signed `r` and `s` parameters, which the package's [back route](back-url.md) verifies.
6. Fulfil the order from the [IPN](ipn-webhook.md), or from a server-side `status()` or `query()` call, never from the synchronous response or the back redirect alone.

## Backend

Take the amount, the order reference and the return URL from your own data, not from the browser.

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

### Request fields

- The currency, the amount, the order reference and the customer's email address, as for a normal payment.
- `google_pay_token`: `paymentMethodData.tokenizationData.token` from Google Pay, Base64 encoded (`btoa()` in the browser).
- `url`: where SimplePay sends the customer after a 3DS challenge.
- `language`: `HU` unless you set it.
- `transaction_type`: `TransactionType::Cit` unless you set it.
- `three_ds_req_auth_method`: how the customer is registered with you: `01` for a guest, `02` for a customer registered with you, `05` for a third-party login.
- `invoice`, `customer`: optional billing data.
- `timeout`: how long the payment stays open, instead of `SIMPLEPAY_TIMEOUT`.

### Response

- `transaction_id`, `order_ref`: the transaction and your order reference.
- `currency`, `total`: when SimplePay returns them.
- `redirect_url`: set only when a 3DS challenge is required; `requires_challenge()` tells the same.

A 3DS challenge (error code `3004`) is a normal outcome here and does not fail the call. Every other error code is an `Error::Api`.

## Frontend

`GooglePayButtonConfig` serializes to these keys:

- `gpayMerchantId`, `gpayMerchantName`: your Google Pay settings.
- `gpayEnvironment`: `TEST` in the sandbox, `PRODUCTION` otherwise.
- `gateway`: `simplepay`.
- `gatewayMerchantId`: your SimplePay merchant account for the currency.
- `paymentType`: `CARD`.
- `total`, `currency`: the amount shown in the Google Pay sheet.

A minimal page, based on the official sample. `simplePayTransaction` is the button configuration, and `authorizationEndpoint` is your route that charges the token:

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

A route in the `web` group needs the CSRF token of your application in the request as well.

## Testing

In the sandbox the button runs in Google's `TEST` environment. The official checklist asks you to test:

- a successful payment without 3DS, staying on the checkout page;
- a failed payment without 3DS;
- the `3004` response and the redirect to the challenge;
- a successful 3DS challenge and the return to `url`;
- a failed, cancelled and expired 3DS challenge;
- a missing or invalid `r` or `s` parameter;
- the back redirect and the IPN arriving in either order;
- a customer who never returns to your site.
