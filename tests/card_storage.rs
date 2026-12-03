//! Stored cards against a faked SimplePay API. The expected bodies follow the PHP package's tests.

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, BrowserData, CardStorageDoRequest, Currency, Error, ErrorCode, Item, RecurringRequest,
    SimplePay, TransactionType,
};
use serde_json::Value;

mod common;

use common::{EUR_KEY, HUF_KEY, SDK_VERSION, accepted, create, sent, sent_all, signed};

fn browser() -> BrowserData {
    BrowserData {
        accept: "text/html".to_owned(),
        agent: "Mozilla/5.0".to_owned(),
        ip: Some("203.0.113.10".to_owned()),
        java_enabled: false,
        language: "hu-HU".to_owned(),
        color_depth: 24,
        screen_height: 1080,
        screen_width: 1920,
        time_zone: -120,
    }
}

fn one_click() -> CardStorageDoRequest {
    CardStorageDoRequest::new(
        Currency::Huf,
        "card-1",
        "ORD-1",
        1500,
        "test@example.com",
        "https://example.com/back",
    )
}

#[laravel::test(app = create)]
async fn a_one_click_payment_sends_the_official_do_fields(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/do",
        signed(
            &json!({"transactionId": 123_456, "orderRef": "ORD-1"}),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .card_storage()
        .do_payment(
            &one_click()
                .card_secret("secret")
                .three_ds_req_auth_method("02")
                .browser(browser()),
        )
        .await
        .unwrap();

    assert_eq!(
        response,
        json!({"transactionId": 123_456, "orderRef": "ORD-1"})
    );

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/do");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-1",
            "methods": ["CARD"],
            "currency": "HUF",
            "cardId": "card-1",
            "cardSecret": "secret",
            "total": 1500.0,
            "customerEmail": "test@example.com",
            "type": "CIT",
            "threeDSReqAuthMethod": "02",
            "browser": {
                "accept": "text/html",
                "agent": "Mozilla/5.0",
                "ip": "203.0.113.10",
                "java": false,
                "lang": "hu-HU",
                "color": 24,
                "height": 1080,
                "width": 1920,
                "tz": -120,
            },
            "url": "https://example.com/back",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_one_click_payment_sends_its_other_optional_fields(app: Application) {
    let http = client::fake().with("*/v2/do", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .card_storage()
        .do_payment(
            &one_click()
                .transaction_type(TransactionType::Mit)
                .customer("Customer Name")
                .invoice(Address::new(
                    "Customer Kft.",
                    "hu",
                    "Budapest",
                    "1111",
                    "Main Street 1",
                ))
                .items([Item::new("Product", 1500)])
                .legacy_recurring(true),
        )
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-1",
            "methods": ["CARD"],
            "currency": "HUF",
            "cardId": "card-1",
            "total": 1500.0,
            "customerEmail": "test@example.com",
            "customer": "Customer Name",
            "type": "MIT",
            "invoice": {
                "name": "Customer Kft.",
                "country": "hu",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
            },
            "url": "https://example.com/back",
            "items": [{"title": "Product", "amount": 1, "price": 1500.0}],
            "legacyRecurring": true,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_3ds_challenge_is_an_error_that_keeps_the_redirect_url(app: Application) {
    let _http = client::fake().with(
        "*/v2/do",
        signed(
            &json!({
                "errorCodes": [3004],
                "transactionId": 123_456,
                "redirectUrl": "https://sandbox.simplepay.hu/3ds/challenge",
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .card_storage()
        .do_payment(&one_click())
        .await
        .unwrap_err();

    let Error::Api(error) = error else {
        panic!("expected an API error, got {error}");
    };

    assert!(error.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT));
    assert_eq!(
        error.body()["redirectUrl"],
        "https://sandbox.simplepay.hu/3ds/challenge"
    );
}

#[laravel::test(app = create)]
async fn a_recurring_payment_sends_the_recurring_token(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/dorecurring",
        accepted(HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .card_storage()
        .do_recurring(
            &RecurringRequest::new(
                Currency::Huf,
                "token-1",
                "SUB-1",
                9900,
                "test@example.com",
                "https://example.com/back",
                TransactionType::Mit,
            )
            .three_ds_req_auth_method("02")
            .customer("Customer Name"),
        )
        .await
        .unwrap();

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/dorecurring");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "SUB-1",
            "methods": ["CARD"],
            "currency": "HUF",
            "token": "token-1",
            "total": 9900.0,
            "customerEmail": "test@example.com",
            "customer": "Customer Name",
            "url": "https://example.com/back",
            "type": "MIT",
            "threeDSReqAuthMethod": "02",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn card_and_token_calls_name_the_currency_and_the_card_or_token(app: Application) {
    let http = client::fake()
        .with("*/v2/cardquery", accepted(HUF_KEY))
        .with("*/v2/cardcancel", accepted(HUF_KEY))
        .with("*/v2/tokenquery", accepted(EUR_KEY))
        .with("*/v2/tokencancel", accepted(EUR_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    let cards = simplepay.card_storage();

    cards
        .card_query(Currency::Huf, "card-1", false)
        .await
        .unwrap();
    cards
        .card_query(Currency::Huf, "card-1", true)
        .await
        .unwrap();
    cards.card_cancel(Currency::Huf, "card-1").await.unwrap();
    cards.token_query(Currency::Eur, "token-1").await.unwrap();
    cards.token_cancel(Currency::Eur, "token-1").await.unwrap();

    let huf = |extra: Value| {
        merge(
            json!({"merchant": "TEST_HUF_MERCHANT", "currency": "HUF"}),
            &extra,
        )
    };
    let eur = |extra: Value| {
        merge(
            json!({"merchant": "TEST_EUR_MERCHANT", "currency": "EUR"}),
            &extra,
        )
    };

    assert_eq!(
        sent_all(&http),
        [
            (
                "https://sandbox.simplepay.hu/payment/v2/cardquery".to_owned(),
                huf(json!({"cardId": "card-1", "history": false})),
            ),
            (
                "https://sandbox.simplepay.hu/payment/v2/cardquery".to_owned(),
                huf(json!({"cardId": "card-1", "history": true})),
            ),
            (
                "https://sandbox.simplepay.hu/payment/v2/cardcancel".to_owned(),
                huf(json!({"cardId": "card-1"})),
            ),
            (
                "https://sandbox.simplepay.hu/payment/v2/tokenquery".to_owned(),
                eur(json!({"token": "token-1"})),
            ),
            (
                "https://sandbox.simplepay.hu/payment/v2/tokencancel".to_owned(),
                eur(json!({"token": "token-1"})),
            ),
        ]
    );
}

/// `base` with the fields of `extra` and the SDK version every request carries.
fn merge(mut base: Value, extra: &Value) -> Value {
    let fields = base.as_object_mut().unwrap();
    fields.extend(extra.as_object().unwrap().clone());
    fields.insert("sdkVersion".to_owned(), SDK_VERSION.into());

    base
}

#[test]
fn debug_output_hides_the_card_secret_and_the_token() {
    let one_click = format!("{:?}", one_click().card_secret("the-card-secret"));
    let recurring = format!(
        "{:?}",
        RecurringRequest::new(
            Currency::Huf,
            "the-recurring-token",
            "SUB-1",
            9900,
            "test@example.com",
            "https://example.com/back",
            TransactionType::Mit,
        )
    );

    assert!(one_click.contains("card-1"), "{one_click}");
    assert!(!one_click.contains("the-card-secret"), "{one_click}");
    assert!(!recurring.contains("the-recurring-token"), "{recurring}");
}
