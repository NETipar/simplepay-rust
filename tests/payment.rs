//! Payments against a faked SimplePay API. The expected bodies follow the PHP package's tests.

use std::time::Duration;

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, FakeResponse, HttpFake};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use netipar_simplepay::{
    Address, Currency, Decimal, Error, ErrorCode, FinishRequest, Item, PaymentMethod,
    PaymentRequest, PaymentStatus, Recurring, RedirectUrls, RefundRequest, SimplePay,
    SimplePayConfig, SimplePayServiceProvider, signature,
};
use serde_json::Value;

const HUF_KEY: &str = "TEST_HUF_SECRET_KEY";
const EUR_KEY: &str = "TEST_EUR_SECRET_KEY";
const SDK_VERSION: &str = "SimplePay_Rust_SDK_2.1_Laravel";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("SIMPLEPAY_HUF_MERCHANT", "TEST_HUF_MERCHANT"),
            ("SIMPLEPAY_HUF_SECRET_KEY", HUF_KEY),
            ("SIMPLEPAY_EUR_MERCHANT", "TEST_EUR_MERCHANT"),
            ("SIMPLEPAY_EUR_SECRET_KEY", EUR_KEY),
        ])
        .with_providers(|providers| {
            providers.add(SimplePayServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/pay", pay);
            });
        })
}

/// A host route that starts a payment, as an application's handler would.
async fn pay(simplepay: Inject<SimplePay>) -> laravel::Result<Redirect> {
    let response = simplepay.payment().start(&start_request()).await?;

    Ok(Redirect::to(response.payment_url))
}

fn create() -> Application {
    configure().create()
}

/// A response as SimplePay sends it: a JSON body with its signature in the header.
fn signed(body: &Value, secret_key: &str) -> FakeResponse {
    let json = body.to_string();

    client::response()
        .header("Content-Type", "application/json")
        .header("Signature", &signature::sign(secret_key, &json))
        .body(json)
}

/// The URL and the body of the only request sent, after checking that the request is signed with
/// the merchant's key and carries a fresh salt. The salt is left out of the returned body.
fn sent(http: &HttpFake, secret_key: &str) -> (String, Value) {
    let requests = http.sent();
    assert_eq!(requests.len(), 1, "exactly one request should be sent");
    let request = &requests[0];

    let signature = request.header("Signature").expect("a signed request");
    assert!(signature::verify(secret_key, request.body(), signature));
    assert_eq!(request.header("Content-Type"), Some("application/json"));

    let mut body: Value = request.json().expect("a JSON body");
    let salt = body
        .as_object_mut()
        .unwrap()
        .remove("salt")
        .expect("a salt");
    let salt = salt.as_str().expect("a text salt");
    assert_eq!(salt.len(), 32);
    assert!(salt.chars().all(|character| character.is_ascii_hexdigit()));

    (request.url().to_owned(), body)
}

fn start_request() -> PaymentRequest {
    PaymentRequest::new(
        Currency::Huf,
        1500,
        "ORD-001",
        "test@example.com",
        "HU",
        "https://example.com/payment/back",
    )
}

fn noon() -> Timestamp {
    "2026-12-03T12:00:00Z".parse().unwrap()
}

#[laravel::test(app = create)]
async fn start_sends_a_signed_request_and_reads_the_response(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/start",
        signed(
            &json!({
                "transactionId": 12345,
                "paymentUrl": "https://sandbox.simplepay.hu/pay/12345",
                "timeout": "2026-12-03T13:10:00+01:00",
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay.payment().start(&start_request()).await.unwrap();

    assert_eq!(response.transaction_id, 12345);
    assert_eq!(
        response.payment_url,
        "https://sandbox.simplepay.hu/pay/12345"
    );
    assert_eq!(
        response.timeout.as_deref(),
        Some("2026-12-03T13:10:00+01:00")
    );
    assert_eq!(response.tokens, Vec::<String>::new());

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/start");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-001",
            "currency": "HUF",
            "customerEmail": "test@example.com",
            "language": "HU",
            "sdkVersion": SDK_VERSION,
            "methods": ["CARD"],
            "total": 1500.0,
            "timeout": "2026-12-03T12:10:00+00:00",
            "url": "https://example.com/payment/back",
        })
    );
}

/// A start request with every optional field set.
fn request_with_every_option() -> PaymentRequest {
    PaymentRequest::new(
        Currency::Eur,
        Decimal::new(2550, 2),
        "ORD-002",
        "test@example.com",
        "EN",
        "https://example.com/back",
    )
    .methods([PaymentMethod::Card, PaymentMethod::Wire])
    .timeout(Duration::from_secs(90))
    .invoice(
        Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1")
            .company("Example Ltd.")
            .state("Budapest")
            .address2("2nd floor")
            .phone("+36201234567"),
    )
    .delivery(Address::new(
        "Jane Doe",
        "hu",
        "Debrecen",
        "4024",
        "Side Street 2",
    ))
    .items([
        Item::new("Product", 10)
            .quantity(2)
            .reference("SKU-1")
            .description("Blue, size M")
            .tax(0),
        Item::new("Gift wrap", Decimal::new(550, 2)),
    ])
    .two_step(true)
    .card_secret("customer-secret")
    .recurring(Recurring::new(3, "2027-12-31T00:00:00+02:00", 10_000))
    .three_ds_req_auth_method("02")
    .shipping_cost(5)
    .discount(Decimal::new(250, 2))
    .customer("John Doe")
    .urls(
        RedirectUrls::new(
            "https://example.com/payment/success",
            "https://example.com/payment/fail",
            "https://example.com/payment/cancel",
            "https://example.com/payment/timeout",
        )
        .pending("https://example.com/payment/pending"),
    )
}

#[laravel::test(app = create)]
async fn a_handler_starts_a_payment_and_sends_the_customer_to_the_payment_page(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/start",
        signed(
            &json!({"transactionId": 12345, "paymentUrl": "https://sandbox.simplepay.hu/pay/12345"}),
            HUF_KEY,
        ),
    );

    app.get("/pay")
        .await
        .assert_redirect_to("https://sandbox.simplepay.hu/pay/12345");

    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn start_sends_every_optional_field_under_its_official_name(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with(
        "*/v2/start",
        signed(
            &json!({"transactionId": 12345, "paymentUrl": "https://example.com/pay"}),
            EUR_KEY,
        ),
    );
    let simplepay = app.resolve::<SimplePay>().await;

    simplepay
        .payment()
        .start(&request_with_every_option())
        .await
        .unwrap();

    let (_, body) = sent(&http, EUR_KEY);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_EUR_MERCHANT",
            "orderRef": "ORD-002",
            "currency": "EUR",
            "customerEmail": "test@example.com",
            "language": "EN",
            "sdkVersion": SDK_VERSION,
            "methods": ["CARD", "WIRE"],
            "total": 25.5,
            "timeout": "2026-12-03T12:01:30+00:00",
            "url": "https://example.com/back",
            "invoice": {
                "name": "John Doe",
                "company": "Example Ltd.",
                "country": "hu",
                "state": "Budapest",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
                "address2": "2nd floor",
                "phone": "+36201234567",
            },
            "delivery": {
                "name": "Jane Doe",
                "country": "hu",
                "city": "Debrecen",
                "zip": "4024",
                "address": "Side Street 2",
            },
            "items": [
                {"ref": "SKU-1", "title": "Product", "desc": "Blue, size M", "amount": 2, "price": 10.0, "tax": 0.0},
                {"title": "Gift wrap", "amount": 1, "price": 5.5},
            ],
            "twoStep": true,
            "cardSecret": "customer-secret",
            "recurring": {"times": 3, "until": "2027-12-31T00:00:00+02:00", "maxAmount": 10000.0},
            "threeDSReqAuthMethod": "02",
            "shippingCost": 5.0,
            "discount": 2.5,
            "customer": "John Doe",
            "urls": {
                "success": "https://example.com/payment/success",
                "fail": "https://example.com/payment/fail",
                "cancel": "https://example.com/payment/cancel",
                "timeout": "https://example.com/payment/timeout",
                "pending": "https://example.com/payment/pending",
            },
        })
    );
}

#[laravel::test(app = create)]
async fn start_reads_a_text_identifier_and_the_recurring_tokens(app: Application) {
    let _http = client::fake().with(
        "*/v2/start",
        signed(
            &json!({
                "transactionId": "502272810",
                "paymentUrl": "https://sandbox.simplepay.hu/pay/pay/pspHU/abc",
                "tokens": ["SPT-1", "SPT-2", "SPT-3"],
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay.payment().start(&start_request()).await.unwrap();

    assert_eq!(response.transaction_id, 502_272_810);
    assert_eq!(response.timeout, None);
    assert_eq!(response.tokens, ["SPT-1", "SPT-2", "SPT-3"]);
}

#[laravel::test]
async fn the_live_system_has_its_own_url() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<SimplePayConfig>().sandbox = false;
        })
        .create();

    app.scope(async || {
        let http = client::fake();
        let simplepay = laravel::resolve::<SimplePay>().await.unwrap();

        let _ = simplepay.payment().start(&start_request()).await;

        let (url, _) = sent(&http, HUF_KEY);
        assert_eq!(url, "https://secure.simplepay.hu/payment/v2/start");
    })
    .await;
}

#[laravel::test(app = create)]
async fn finish_charges_a_two_step_payment(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/finish",
        signed(
            &json!({"transactionId": 12345, "approveTotal": 1000.0}),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .finish(&FinishRequest::new(
            Currency::Huf,
            12345,
            "ORD-001",
            1000,
            1500,
        ))
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 12345);
    assert_eq!(response.total, Decimal::from(1000));

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/finish");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-001",
            "transactionId": 12345,
            "currency": "HUF",
            "originalTotal": 1500.0,
            "approveTotal": 1000.0,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn refund_returns_what_is_left_of_the_payment(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/refund",
        signed(
            &json!({"transactionId": 12345, "remainingTotal": "500.0"}),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .refund(&RefundRequest::new(Currency::Huf, 12345, "ORD-001", 1000))
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 12345);
    assert_eq!(response.remaining_total, Decimal::from(500));

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/refund");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "ORD-001",
            "transactionId": 12345,
            "currency": "HUF",
            "refundTotal": 1000.0,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn query_reads_a_transaction_by_its_identifier(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/query",
        signed(
            &json!({
                "merchant": "TEST_HUF_MERCHANT",
                "transactions": [{
                    "transactionId": 12345,
                    "orderRef": "ORD-001",
                    "status": "FINISHED",
                    "total": 1500.0,
                    "currency": "HUF",
                    "merchant": "TEST_HUF_MERCHANT",
                    "remainingTotal": 0,
                    "paymentDate": "2026-02-10T12:00:00+01:00",
                    "finishDate": "2026-02-10T12:01:00+01:00",
                    "method": "CARD",
                }],
                "totalCount": 1,
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .query(Currency::Huf, 12345)
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 12345);
    assert_eq!(response.order_ref, "ORD-001");
    assert_eq!(response.status, PaymentStatus::Finished);
    assert_eq!(response.total, Decimal::from(1500));
    assert_eq!(response.currency, Currency::Huf);
    assert_eq!(response.merchant, "TEST_HUF_MERCHANT");
    assert_eq!(response.remaining_total, Some(Decimal::ZERO));
    assert_eq!(
        response.payment_date.as_deref(),
        Some("2026-02-10T12:00:00+01:00")
    );
    assert_eq!(
        response.finish_date.as_deref(),
        Some("2026-02-10T12:01:00+01:00")
    );
    assert_eq!(response.method.as_deref(), Some("CARD"));

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/query");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "currency": "HUF",
            "transactionIds": [12345],
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn query_by_order_reference_fills_what_the_transaction_leaves_out(app: Application) {
    let http = client::fake().with(
        "*/v2/query",
        signed(
            &json!({
                "transactions": [{
                    "transactionId": "67890",
                    "orderRef": "ORD-002",
                    "status": "AUTHORIZED",
                    "total": "25.5",
                }],
            }),
            EUR_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .query(Currency::Eur, "ORD-002")
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 67890);
    assert_eq!(response.status, PaymentStatus::Authorized);
    assert_eq!(response.total, Decimal::new(255, 1));
    assert_eq!(response.currency, Currency::Eur);
    assert_eq!(response.merchant, "TEST_EUR_MERCHANT");
    assert_eq!(response.remaining_total, None);

    let (_, body) = sent(&http, EUR_KEY);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_EUR_MERCHANT",
            "currency": "EUR",
            "orderRefs": ["ORD-002"],
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn query_without_a_transaction_is_an_error(app: Application) {
    let _http = client::fake().with(
        "*/v2/query",
        signed(&json!({"transactions": [], "totalCount": 0}), HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .query(Currency::Huf, "ORD-UNKNOWN")
        .await
        .unwrap_err();

    assert!(matches!(error, Error::TransactionNotFound), "{error}");
    assert_eq!(error.to_string(), "No transactions found in query response");
}

#[laravel::test(app = create)]
async fn status_reads_only_the_state_of_a_transaction(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/status",
        signed(
            &json!({
                "salt": "response-salt",
                "merchant": "TEST_HUF_MERCHANT",
                "orderRef": "ORD-001",
                "transactionId": 12345,
                "status": "INPAYMENT",
                "endState": false,
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .status(Currency::Huf, 12345)
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 12345);
    assert_eq!(response.order_ref, "ORD-001");
    assert_eq!(response.status, PaymentStatus::InPayment);
    assert!(!response.end_state);
    assert_eq!(response.merchant, "TEST_HUF_MERCHANT");

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/v2/status");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "transactionId": 12345,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn status_names_a_transaction_by_its_order_reference(app: Application) {
    let http = client::fake().with(
        "*/v2/status",
        signed(
            &json!({
                "salt": "response-salt",
                "merchant": "TEST_EUR_MERCHANT",
                "orderRef": "ORD-002",
                "transactionId": "67890",
                "status": "FINISHED",
                "endState": true,
            }),
            EUR_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .status(Currency::Eur, "ORD-002")
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 67890);
    assert_eq!(response.status, PaymentStatus::Finished);
    assert!(response.end_state);

    let (_, body) = sent(&http, EUR_KEY);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_EUR_MERCHANT",
            "orderRef": "ORD-002",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn cancel_returns_the_response_as_it_is(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/v2/transactionCancel",
        signed(
            &json!({"transactionId": 12345, "status": "CANCELLED"}),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .payment()
        .cancel(Currency::Huf, 12345)
        .await
        .unwrap();

    assert_eq!(
        response,
        json!({"transactionId": 12345, "status": "CANCELLED"})
    );

    let (url, body) = sent(&http, HUF_KEY);

    assert_eq!(
        url,
        "https://sandbox.simplepay.hu/payment/v2/transactionCancel"
    );
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "currency": "HUF",
            "transactionId": 12345,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn error_codes_become_an_api_error_that_keeps_the_body(app: Application) {
    let _http = client::fake().with(
        "*/v2/start",
        signed(
            &json!({
                "errorCodes": [5083, "5044"],
                "orderRef": "ORD-ERR",
                "merchant": "TEST_HUF_MERCHANT",
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "[5083] Token times szükséges; [5044] Recurring nincs engedélyezve"
    );

    let Error::Api(error) = error else {
        panic!("expected an API error, got {error}");
    };

    assert!(error.has(ErrorCode::TOKEN_TIMES_REQUIRED));
    assert!(error.has(5044));
    assert_eq!(error.body()["orderRef"], "ORD-ERR");
}

#[laravel::test(app = create)]
async fn an_http_error_status_is_an_error_with_the_body(app: Application) {
    let _http = client::fake().with(
        "*/v2/start",
        client::response().status(500).body("Internal Server Error"),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert!(
        matches!(&error, Error::Http { status: 500, body } if body == "Internal Server Error"),
        "{error}"
    );
    assert_eq!(
        error.to_string(),
        "SimplePay API error: HTTP 500 - Internal Server Error"
    );
}

#[laravel::test(app = create)]
async fn a_response_signed_with_another_key_is_refused(app: Application) {
    let _http = client::fake().with(
        "*/v2/start",
        signed(
            &json!({"transactionId": 12345, "paymentUrl": "https://example.com/pay"}),
            "another-key",
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InvalidSignature), "{error}");
}

#[laravel::test(app = create)]
async fn a_response_without_a_signature_is_refused(app: Application) {
    let _http = client::fake().with(
        "*/v2/start",
        json!({"transactionId": 12345, "paymentUrl": "https://example.com/pay"}),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InvalidSignature), "{error}");
    assert_eq!(
        error.to_string(),
        "SimplePay response signature verification failed"
    );
}

#[laravel::test(app = create)]
async fn a_signed_response_of_another_shape_is_a_json_error(app: Application) {
    let _http = client::fake().with("*/v2/start", signed(&json!({"unexpected": true}), HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Json(_)), "{error}");
}

#[laravel::test(app = create)]
async fn a_failed_connection_is_a_transport_error(app: Application) {
    let _http = client::fake().with("*/v2/start", client::failed_connection());

    let simplepay = app.resolve::<SimplePay>().await;
    let error = simplepay
        .payment()
        .start(&start_request())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Transport(_)), "{error}");
}

#[laravel::test(app = create)]
async fn a_currency_without_a_merchant_account_sends_nothing(app: Application) {
    let http = client::fake();
    let simplepay = app.resolve::<SimplePay>().await;

    let error = simplepay
        .payment()
        .status(Currency::Usd, 12345)
        .await
        .unwrap_err();

    assert!(
        matches!(error, Error::MerchantNotConfigured(Currency::Usd)),
        "{error}"
    );
    http.assert_nothing_sent();
}
