//! Instant payments, Apple Pay and Google Pay against a faked SimplePay API. The expected bodies
//! follow the PHP package's tests, and the official SDK samples for the fields it doesn't have.

use std::time::Duration;

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, ApplePayDoRequest, ApplePayStartRequest, Currency, Decimal, EamStartRequest, Error,
    ErrorCode, GooglePayDoRequest, Item, RedirectUrls, SimplePay, SimplePayConfig,
};
use serde_json::Value;

mod common;

use common::{HUF_KEY, SDK_VERSION, accepted, configure, create, noon, sent, signed};

fn google_pay_request() -> GooglePayDoRequest {
    GooglePayDoRequest::new(
        Currency::Huf,
        1500,
        "ORD-GPAY-001",
        "test@example.com",
        "eyJzaWduYXR1cmUiOiJ0ZXN0In0=",
        "https://example.com/simplepay/back",
    )
    .three_ds_req_auth_method("02")
    .invoice(Address::new(
        "Customer Kft.",
        "hu",
        "Budapest",
        "1111",
        "Main Street 1",
    ))
}

/// Fakes the Google Pay endpoint with a signed response and charges [`google_pay_request`].
async fn charge_google_pay(
    app: &Application,
    response: &Value,
) -> Result<netipar_simplepay::GooglePayResponse, Error> {
    let _http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/dogooglepay",
        signed(response, HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;

    simplepay
        .payment()
        .do_google_pay(&google_pay_request())
        .await
}

#[laravel::test(app = create)]
async fn an_instant_payment_sends_the_eam_type_the_language_and_the_timeout(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/starteam",
        accepted(HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .start_eam(
            &EamStartRequest::new(
                Currency::Huf,
                3000,
                "EAM-1",
                "test@example.com",
                "https://example.com/back",
            )
            .eam_type(4)
            .language("EN")
            .timeout(Duration::from_secs(90)),
        )
        .await
        .unwrap();

    assert_eq!(response["transactionId"], 123_456);

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/starteam");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "EAM-1",
            "currency": "HUF",
            "total": 3000.0,
            "customerEmail": "test@example.com",
            "language": "EN",
            "eamType": 4,
            "timeout": "2026-12-03T12:01:30+00:00",
            "url": "https://example.com/back",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn an_instant_payment_defaults_to_a_qr_code_in_hungarian(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/v2/starteam", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .payment()
        .start_eam(&EamStartRequest::new(
            Currency::Huf,
            3000,
            "EAM-1",
            "test@example.com",
            "https://example.com/back",
        ))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(body["eamType"], 1);
    assert_eq!(body["language"], "HU");
    assert_eq!(body["timeout"], "2026-12-03T12:10:00+00:00");
}

#[laravel::test(app = create)]
async fn an_instant_payment_sends_every_optional_field_under_its_official_name(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/v2/starteam", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .payment()
        .start_eam(
            // The customer gives the email address on the payment page.
            &EamStartRequest::new(Currency::Huf, 3000, "EAM-1", "", "https://example.com/back")
                .invoice(Address::new(
                    "John Doe",
                    "hu",
                    "Budapest",
                    "1111",
                    "Main Street 1",
                ))
                .delivery(Address::new(
                    "Jane Doe",
                    "hu",
                    "Debrecen",
                    "4024",
                    "Side Street 2",
                ))
                .shipping_cost(20)
                .discount(Decimal::new(250, 2))
                .customer("John Doe")
                .items([Item::new("Product", 5)])
                .two_step(true)
                .urls(RedirectUrls::new(
                    "https://example.com/payment/success",
                    "https://example.com/payment/fail",
                    "https://example.com/payment/cancel",
                    "https://example.com/payment/timeout",
                ))
                .may_select_email(true)
                .may_select_invoice(true)
                .may_select_delivery(["HU", "AT"]),
        )
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "EAM-1",
            "currency": "HUF",
            "total": 3000.0,
            "language": "HU",
            "eamType": 1,
            "timeout": "2026-12-03T12:10:00+00:00",
            "url": "https://example.com/back",
            "invoice": {
                "name": "John Doe",
                "country": "hu",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
            },
            "delivery": {
                "name": "Jane Doe",
                "country": "hu",
                "city": "Debrecen",
                "zip": "4024",
                "address": "Side Street 2",
            },
            "shippingCost": 20.0,
            "discount": 2.5,
            "customer": "John Doe",
            "items": [{"title": "Product", "amount": 1, "price": 5.0}],
            "twoStep": true,
            "urls": {
                "success": "https://example.com/payment/success",
                "fail": "https://example.com/payment/fail",
                "cancel": "https://example.com/payment/cancel",
                "timeout": "https://example.com/payment/timeout",
            },
            "maySelectEmail": true,
            "maySelectInvoice": true,
            "maySelectDelivery": ["HU", "AT"],
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn an_apple_pay_session_names_the_registered_domain(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/startapplepay",
        accepted(HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .payment()
        .start_apple_pay(
            &ApplePayStartRequest::new(
                Currency::Huf,
                10,
                "AP-1",
                "test@example.com",
                "https://example.com/back",
                "shop.example.com",
            )
            .language("EN"),
        )
        .await
        .unwrap();

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/startapplepay");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "AP-1",
            "currency": "HUF",
            "total": 10.0,
            "customerEmail": "test@example.com",
            "language": "EN",
            "domain": "shop.example.com",
            "timeout": "2026-12-03T12:10:00+00:00",
            "url": "https://example.com/back",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn an_apple_pay_session_sends_every_optional_field_under_its_official_name(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/v2/startapplepay", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .payment()
        .start_apple_pay(
            &ApplePayStartRequest::new(
                Currency::Huf,
                10,
                "AP-1",
                "test@example.com",
                "https://example.com/back",
                "shop.example.com",
            )
            .invoice(Address::new(
                "John Doe",
                "hu",
                "Budapest",
                "1111",
                "Main Street 1",
            ))
            .delivery(Address::new(
                "Jane Doe",
                "hu",
                "Debrecen",
                "4024",
                "Side Street 2",
            ))
            .shipping_cost(20)
            .discount(Decimal::new(250, 2))
            .customer("John Doe")
            .items([Item::new("Product", 5)])
            .three_ds_req_auth_method("02"),
        )
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "AP-1",
            "currency": "HUF",
            "total": 10.0,
            "customerEmail": "test@example.com",
            "language": "HU",
            "domain": "shop.example.com",
            "timeout": "2026-12-03T12:10:00+00:00",
            "url": "https://example.com/back",
            "invoice": {
                "name": "John Doe",
                "country": "hu",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
            },
            "delivery": {
                "name": "Jane Doe",
                "country": "hu",
                "city": "Debrecen",
                "zip": "4024",
                "address": "Side Street 2",
            },
            "shippingCost": 20.0,
            "discount": 2.5,
            "customer": "John Doe",
            "items": [{"title": "Product", "amount": 1, "price": 5.0}],
            "threeDSReqAuthMethod": "02",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn an_apple_pay_payment_completes_with_the_apple_pay_token(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/doapplepay",
        accepted(HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .payment()
        .do_apple_pay(&ApplePayDoRequest::new(
            Currency::Huf,
            581_841_992,
            "AP-1",
            "apple-pay-token",
        ))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "AP-1",
            "currency": "HUF",
            "transactionId": 581_841_992,
            "applePayToken": "apple-pay-token",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_google_pay_charge_sends_the_token_and_reads_the_response(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/dogooglepay",
        signed(
            &json!({
                "transactionId": 10_312_754,
                "orderRef": "ORD-GPAY-001",
                "currency": "HUF",
                "total": 1500.0,
                "merchant": "TEST_HUF_MERCHANT",
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .do_google_pay(&google_pay_request())
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 10_312_754);
    assert_eq!(response.order_ref, "ORD-GPAY-001");
    assert_eq!(response.currency, Some(Currency::Huf));
    assert_eq!(response.total, Some(Decimal::from(1500)));
    assert_eq!(response.redirect_url, None);
    assert!(!response.requires_challenge());

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/dogooglepay");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-GPAY-001",
            "currency": "HUF",
            "total": 1500.0,
            "customerEmail": "test@example.com",
            "language": "HU",
            "googlePayToken": "eyJzaWduYXR1cmUiOiJ0ZXN0In0=",
            "type": "CIT",
            "threeDSReqAuthMethod": "02",
            "invoice": {
                "name": "Customer Kft.",
                "country": "hu",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
            },
            "url": "https://example.com/simplepay/back",
            "timeout": "2026-12-03T12:10:00+00:00",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_3ds_challenge_is_a_google_pay_response_with_a_redirect(app: Application) {
    let response = charge_google_pay(
        &app,
        &json!({
            "errorCodes": [3004],
            "transactionId": 10_312_754,
            "orderRef": "ORD-GPAY-001",
            "currency": "HUF",
            "total": 1500.0,
            "redirectUrl": "https://sb-checkout.simplepay.hu/pay/pay/pspHU/challenge",
        }),
    )
    .await
    .unwrap();

    assert!(response.requires_challenge());
    assert_eq!(
        response.redirect_url.as_deref(),
        Some("https://sb-checkout.simplepay.hu/pay/pay/pspHU/challenge")
    );
    assert_eq!(response.transaction_id, 10_312_754);
}

#[laravel::test(app = create)]
async fn a_challenge_without_a_redirect_or_a_transaction_stays_an_error(app: Application) {
    let without_redirect = charge_google_pay(
        &app,
        &json!({"errorCodes": [3004], "transactionId": 10_312_754, "orderRef": "ORD-GPAY-001"}),
    )
    .await
    .unwrap_err();

    let without_transaction = charge_google_pay(
        &app,
        &json!({
            "errorCodes": [3004],
            "redirectUrl": "https://sb-checkout.simplepay.hu/pay/pay/pspHU/challenge",
        }),
    )
    .await
    .unwrap_err();

    for error in [without_redirect, without_transaction] {
        assert!(
            matches!(&error, Error::Api(api) if api.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT)),
            "{error}"
        );
    }
}

#[laravel::test(app = create)]
async fn another_error_code_fails_a_google_pay_charge(app: Application) {
    let error = charge_google_pay(
        &app,
        &json!({"errorCodes": [5321], "orderRef": "ORD-GPAY-001"}),
    )
    .await
    .unwrap_err();

    assert!(
        matches!(&error, Error::Api(api) if api.has(5321)),
        "{error}"
    );
}

#[laravel::test]
async fn the_google_pay_button_config_follows_the_settings() {
    let app = configure()
        .with_envs([
            ("SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID", "BCR2DN4TEST"),
            ("SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME", "Test Shop"),
        ])
        .create();

    let simplepay = app.resolve::<SimplePay>().await;
    let config = simplepay
        .payment()
        .google_pay_config(Currency::Eur, Decimal::new(125, 1))
        .unwrap();

    assert_eq!(
        serde_json::to_value(&config).unwrap(),
        json!({
            "gpayMerchantId": "BCR2DN4TEST",
            "gpayMerchantName": "Test Shop",
            "gpayEnvironment": "TEST",
            "gateway": "simplepay",
            "gatewayMerchantId": "TEST_EUR_MERCHANT",
            "paymentType": "CARD",
            "total": "12.5",
            "currency": "EUR",
        })
    );
}

#[laravel::test]
async fn the_google_pay_button_uses_the_production_environment_outside_the_sandbox() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<SimplePayConfig>().sandbox = false;
        })
        .create();

    let simplepay = app.resolve::<SimplePay>().await;
    let payment = simplepay.payment();

    let config = payment.google_pay_config(Currency::Huf, 2500).unwrap();

    assert_eq!(config.gpay_environment, "PRODUCTION");
    assert_eq!(config.gateway_merchant_id, "TEST_HUF_MERCHANT");
    assert_eq!(config.total, "2500");
    assert_eq!(config.gpay_merchant_id, None);

    assert!(matches!(
        payment.google_pay_config(Currency::Usd, 10),
        Err(Error::MerchantNotConfigured(Currency::Usd))
    ));
}
