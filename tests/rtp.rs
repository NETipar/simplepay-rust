//! Request to Pay against a faked SimplePay API. The expected bodies follow the PHP package's
//! tests.

use std::time::Duration;

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, Currency, Item, RedirectUrls, RtpDoRequest, RtpPayment, RtpQuery, RtpRef,
    RtpRefundRequest, RtpStartRequest, SimplePay,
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

    for query in [
        RtpQuery::transaction("168867693"),
        RtpQuery::order_ref("RTP-1"),
        RtpQuery::package("PKG-1"),
        RtpQuery::customer_email("test@example.com")
            .from("2026-12-01T00:00:00+01:00")
            .until("2026-12-31T23:59:59+01:00"),
        RtpQuery::customer_bank_account("002000041111111111111111")
            .detailed(true)
            .refunds(true),
    ] {
        rtp.query(Currency::Huf, &query).await.unwrap();
    }

    let bodies: Vec<_> = sent_all(&http).into_iter().map(|(_, body)| body).collect();

    assert_eq!(
        bodies,
        [
            json!({"merchant": "TEST_HUF_MERCHANT", "transactionIds": ["168867693"], "sdkVersion": SDK_VERSION}),
            json!({"merchant": "TEST_HUF_MERCHANT", "orderRefs": ["RTP-1"], "sdkVersion": SDK_VERSION}),
            json!({"merchant": "TEST_HUF_MERCHANT", "packageRef": "PKG-1", "sdkVersion": SDK_VERSION}),
            json!({
                "merchant": "TEST_HUF_MERCHANT",
                "customerEmail": "test@example.com",
                "from": "2026-12-01T00:00:00+01:00",
                "until": "2026-12-31T23:59:59+01:00",
                "sdkVersion": SDK_VERSION,
            }),
            json!({
                "merchant": "TEST_HUF_MERCHANT",
                "customerBankAccount": "002000041111111111111111",
                "detailed": true,
                "refunds": true,
                "sdkVersion": SDK_VERSION,
            }),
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
async fn a_reverse_names_the_payment_and_the_currency(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/payment/rtp/reverse",
        accepted(EUR_KEY),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let rtp = simplepay.rtp();

    for payment in [
        RtpRef::Transaction("102264204".to_owned()),
        RtpRef::OrderRef("RTP-1".to_owned()),
        RtpRef::Package("PKG-1".to_owned()),
    ] {
        rtp.reverse(Currency::Eur, payment).await.unwrap();
    }

    let bodies: Vec<_> = sent_all(&http).into_iter().map(|(_, body)| body).collect();
    let eur = |key: &str, value: &str| json!({"merchant": "TEST_EUR_MERCHANT", "currency": "EUR", key: value, "sdkVersion": SDK_VERSION});

    assert_eq!(
        bodies,
        [
            eur("transactionId", "102264204"),
            eur("orderRef", "RTP-1"),
            eur("packageRef", "PKG-1"),
        ]
    );
}

#[laravel::test(app = create)]
async fn a_refund_can_name_the_order_instead_of_the_transaction(app: Application) {
    let http = client::fake().with("*/rtp/refund", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .rtp()
        .refund(&RtpRefundRequest::for_order(Currency::Huf, "RTP-1", 15))
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "currency": "HUF",
            "orderRef": "RTP-1",
            "refundTotal": 15.0,
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn a_start_and_a_batch_send_the_optional_fields_of_the_official_samples(app: Application) {
    let http = client::fake()
        .with("*/rtp/start", accepted(HUF_KEY))
        .with("*/rtp/do", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    let rtp = simplepay.rtp();
    let delivery = || Address::new("Customer Name", "hu", "Debrecen", "4024", "Side Street 2");

    rtp.start(
        &RtpStartRequest::new(
            Currency::Huf,
            5000,
            "RTP-1",
            "",
            "https://example.com/back",
            "Customer Name",
        )
        .deadline("2026-12-31T12:00:00+01:00")
        .shipping_cost(20)
        .discount(10)
        .delivery(delivery())
        .may_select_email(true)
        .may_select_invoice(true)
        .may_select_delivery(["HU", "DE"]),
    )
    .await
    .unwrap();

    rtp.do_payments(
        &RtpDoRequest::new(
            Currency::Huf,
            [RtpPayment::new("RTP-2", 510, "b@example.com", "Customer B")
                .deadline("2026-12-31T12:00:00+01:00")
                .items([Item::new("Product", 100).quantity(5).tax(27)])
                .shipping_cost(50)
                .discount(40)
                .invoice(Address::new(
                    "Customer B",
                    "hu",
                    "Budapest",
                    "1111",
                    "Main Street 1",
                ))
                .delivery(delivery())],
        )
        .package_ref("PKG-2"),
    )
    .await
    .unwrap();

    let bodies: Vec<_> = sent_all(&http).into_iter().map(|(_, body)| body).collect();
    let delivery = json!({
        "name": "Customer Name",
        "country": "hu",
        "city": "Debrecen",
        "zip": "4024",
        "address": "Side Street 2",
    });

    assert_eq!(
        bodies[0],
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "RTP-1",
            "currency": "HUF",
            "total": 5000.0,
            "customer": "Customer Name",
            "url": "https://example.com/back",
            "language": "HU",
            "deadline": "2026-12-31T12:00:00+01:00",
            "shippingCost": 20.0,
            "discount": 10.0,
            "delivery": delivery,
            "maySelectEmail": true,
            "maySelectInvoice": true,
            "maySelectDelivery": ["HU", "DE"],
            "sdkVersion": SDK_VERSION,
        })
    );
    assert_eq!(
        bodies[1]["transactions"],
        json!([{
            "orderRef": "RTP-2",
            "total": 510.0,
            "currency": "HUF",
            "customerEmail": "b@example.com",
            "customer": "Customer B",
            "deadline": "2026-12-31T12:00:00+01:00",
            "language": "HU",
            "items": [{"title": "Product", "amount": 5, "price": 100.0, "tax": 27.0}],
            "shippingCost": 50.0,
            "discount": 40.0,
            "invoice": {
                "name": "Customer B",
                "country": "hu",
                "city": "Budapest",
                "zip": "1111",
                "address": "Main Street 1",
            },
            "delivery": delivery,
        }])
    );
}

#[test]
fn debug_output_hides_the_bank_account_number() {
    let payment = format!(
        "{:?}",
        RtpPayment::new("RTP-1", 1000, "a@example.com", "Customer A")
            .customer_bank_account("002000041111111111111111")
    );
    let query = format!(
        "{:?}",
        RtpQuery::customer_bank_account("002000041111111111111111")
    );

    assert!(payment.contains("RTP-1"), "{payment}");
    assert!(!payment.contains("002000041111111111111111"), "{payment}");
    assert!(!query.contains("002000041111111111111111"), "{query}");
}
