//! Request to Pay against a faked SimplePay API. The expected bodies follow the PHP package's
//! tests.

use std::time::Duration;

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, Currency, Item, RedirectUrls, RtpDoRequest, RtpPayment, RtpQuery, RtpRefundRequest,
    RtpStartRequest, SimplePay,
};

mod common;

use common::{EUR_KEY, HUF_KEY, SDK_VERSION, accepted, create, noon, sent, sent_all, signed};

fn start_request() -> RtpStartRequest {
    RtpStartRequest::new(
        Currency::Huf,
        5000,
        "RTP-1",
        "test@example.com",
        "https://example.com/back",
        "Customer Name",
    )
}

#[laravel::test(app = create)]
async fn a_start_sends_the_language_the_deadline_and_the_announcement(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/rtp/start",
        signed(
            &json!({
                "orderRef": "RTP-1",
                "transactionId": 502_272_810,
                "paymentUrl": "https://sandbox.simplepay.hu/pay/rtp/pspHU/abc",
                "currency": "HUF",
                "total": 5000.0,
                "merchant": "TEST_HUF_MERCHANT",
            }),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .rtp()
        .start(
            &start_request()
                .language("EN")
                .deadline("2026-11-01T12:00:00+01:00")
                .additional_info("Invoice 42"),
        )
        .await
        .unwrap();

    assert_eq!(response.transaction_id, 502_272_810);
    assert_eq!(
        response.payment_url,
        "https://sandbox.simplepay.hu/pay/rtp/pspHU/abc"
    );
    assert_eq!(response.timeout, None);

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/rtp/start");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "RTP-1",
            "currency": "HUF",
            "total": 5000.0,
            "customerEmail": "test@example.com",
            "customer": "Customer Name",
            "url": "https://example.com/back",
            "language": "EN",
            "deadline": "2026-11-01T12:00:00+01:00",
            "additionalInfo": "Invoice 42",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_start_without_a_deadline_is_due_in_two_hours_and_five_minutes(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/rtp/start", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay.rtp().start(&start_request()).await.unwrap();

    let (_, body) = sent(&http);

    assert_eq!(body["language"], "HU");
    assert_eq!(body["deadline"], "2026-12-03T14:05:00+00:00");
    assert!(body.get("timeout").is_none());
}

#[laravel::test(app = create)]
async fn a_start_uses_its_timeout_as_the_deadline(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/rtp/start", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .start(&start_request().timeout(Duration::from_secs(90)))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(body["deadline"], "2026-12-03T12:01:30+00:00");
    assert!(body.get("timeout").is_none());
}

#[laravel::test(app = create)]
async fn a_start_sends_the_redirect_urls_the_invoice_and_the_items(app: Application) {
    let http = client::fake().with("*/rtp/start", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .start(
            &start_request()
                .urls(
                    RedirectUrls::new(
                        "https://example.com/payment/success",
                        "https://example.com/payment/fail",
                        "https://example.com/payment/cancel",
                        "https://example.com/payment/timeout",
                    )
                    .pending("https://example.com/payment/pending"),
                )
                .invoice(Address::new(
                    "Customer Kft.",
                    "hu",
                    "Budapest",
                    "1111",
                    "Main Street 1",
                ))
                .items([Item::new("Membership", 5000)]),
        )
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body["urls"],
        json!({
            "success": "https://example.com/payment/success",
            "fail": "https://example.com/payment/fail",
            "cancel": "https://example.com/payment/cancel",
            "timeout": "https://example.com/payment/timeout",
            "pending": "https://example.com/payment/pending",
        })
    );
    assert_eq!(body["invoice"]["city"], "Budapest");
    assert_eq!(
        body["items"],
        json!([{"title": "Membership", "amount": 1, "price": 5000.0}])
    );
}

#[laravel::test(app = create)]
async fn a_batch_is_sent_as_a_package_of_transactions(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/rtp/do",
        signed(&json!({"packageRef": "PKG-1", "total": 1}), HUF_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .rtp()
        .do_payments(
            &RtpDoRequest::new(
                Currency::Huf,
                [
                    RtpPayment::new("RTP-1", 1000, "a@example.com", "Customer A")
                        .deadline("2026-11-30T12:00:00+01:00")
                        .additional_info("Membership fee")
                        .customer_bank_account("002000041111111111111111"),
                ],
            )
            .package_ref("PKG-1"),
        )
        .await
        .unwrap();

    assert_eq!(response["packageRef"], "PKG-1");

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/payment/rtp/do");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "currency": "HUF",
            "packageRef": "PKG-1",
            "transactions": [{
                "orderRef": "RTP-1",
                "total": 1000.0,
                "currency": "HUF",
                "customerEmail": "a@example.com",
                "customer": "Customer A",
                "deadline": "2026-11-30T12:00:00+01:00",
                "additionalInfo": "Membership fee",
                "customerBankAccount": "002000041111111111111111",
                "language": "HU",
            }],
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_batch_gets_a_package_reference_and_deadlines_when_it_has_none(app: Application) {
    app.travel_to(noon());

    let http = client::fake().with("*/rtp/do", accepted(EUR_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .do_payments(&RtpDoRequest::new(
            Currency::Eur,
            [
                RtpPayment::new("RTP-1", 10, "a@example.com", "Customer A"),
                RtpPayment::new("RTP-2", 20, "b@example.com", "Customer B").language("EN"),
            ],
        ))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    let package_ref = body["packageRef"].as_str().unwrap();
    assert_eq!(package_ref.len(), 23);
    assert!(package_ref.starts_with("pkg"));
    assert!(
        package_ref[3..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    );

    assert_eq!(
        body["transactions"],
        json!([
            {
                "orderRef": "RTP-1",
                "total": 10.0,
                "currency": "EUR",
                "customerEmail": "a@example.com",
                "customer": "Customer A",
                "deadline": "2027-01-02T12:00:00+00:00",
                "language": "HU",
            },
            {
                "orderRef": "RTP-2",
                "total": 20.0,
                "currency": "EUR",
                "customerEmail": "b@example.com",
                "customer": "Customer B",
                "deadline": "2027-01-02T12:00:00+00:00",
                "language": "EN",
            },
        ])
    );
}

#[laravel::test(app = create)]
async fn a_query_names_what_it_looks_for_without_the_currency(app: Application) {
    let http = client::fake().with("sandbox.simplepay.hu/payment/rtp/query", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    let rtp = simplepay.rtp();

    rtp.query(Currency::Huf, RtpQuery::Transaction("168867693".to_owned()))
        .await
        .unwrap();
    rtp.query(Currency::Huf, RtpQuery::OrderRef("RTP-1".to_owned()))
        .await
        .unwrap();
    rtp.query(Currency::Huf, RtpQuery::Package("PKG-1".to_owned()))
        .await
        .unwrap();

    let bodies: Vec<_> = sent_all(&http).into_iter().map(|(_, body)| body).collect();

    assert_eq!(
        bodies,
        [
            json!({"merchant": "TEST_HUF_MERCHANT", "transactionIds": ["168867693"], "sdkVersion": SDK_VERSION}),
            json!({"merchant": "TEST_HUF_MERCHANT", "orderRefs": ["RTP-1"], "sdkVersion": SDK_VERSION}),
            json!({"merchant": "TEST_HUF_MERCHANT", "packageRef": "PKG-1", "sdkVersion": SDK_VERSION}),
        ]
    );
}

#[laravel::test(app = create)]
async fn a_refund_sends_the_official_refund_fields(app: Application) {
    let http = client::fake().with("sandbox.simplepay.hu/payment/rtp/refund", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .refund(&RtpRefundRequest::new(Currency::Huf, "102264132", 15).original_total(25))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "currency": "HUF",
            "transactionId": "102264132",
            "refundTotal": 15.0,
            "originalTotal": 25.0,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_reverse_names_the_transaction_and_the_currency(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/rtp/reverse",
        accepted(EUR_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .reverse(Currency::Eur, "102264204")
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_EUR_MERCHANT",
            "currency": "EUR",
            "transactionId": "102264204",
            "sdkVersion": SDK_VERSION,
        })
    );
}
