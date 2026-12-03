//! The IPN route and the events it dispatches. The cases follow the PHP package's tests.

use laravel::event::{self, Event};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Currency, Decimal, Error, IpnReceived, PaymentAuthorized, PaymentCancelled, PaymentFailed,
    PaymentRefunded, PaymentStatus, PaymentSucceeded, PaymentTimedOut, SimplePay, signature,
};
use serde_json::Value;

mod common;

use common::{HUF_KEY, configure, create, noon};

fn payload(status: &str) -> Value {
    json!({
        "orderRef": "ORD-001",
        "transactionId": 12345,
        "status": status,
        "currency": "HUF",
        "total": 1500,
        "finishDate": "2026-02-10T12:00:00+01:00",
        "merchant": "TEST_HUF_MERCHANT",
    })
}

/// Posts a payload as SimplePay does: as JSON, signed with the merchant's key.
async fn post_ipn(app: &Application, payload: &Value) -> TestResponse {
    let body = payload.to_string();

    app.post("/simplepay/ipn")
        .header("Content-Type", "application/json")
        .header("Signature", signature::sign(HUF_KEY, &body))
        .body(body)
        .await
}

#[laravel::test(app = create)]
async fn a_valid_ipn_is_acknowledged_with_the_time_of_reception_and_a_signature(app: Application) {
    app.travel_to(noon());
    let events = event::fake();

    let payload = payload("FINISHED");
    let response = post_ipn(&app, &payload).await;

    response.assert_ok();

    let body = response.text();
    let sent = payload.to_string();

    assert_eq!(
        body,
        format!(
            r#"{},"receiveDate":"2026-12-03T12:00:00+00:00"}}"#,
            sent.strip_suffix('}').unwrap()
        )
    );
    assert!(signature::verify(
        HUF_KEY,
        &body,
        response.header("Signature").expect("a signed response")
    ));

    events.assert_dispatched_where::<IpnReceived>(|event| {
        event.ipn.order_ref == "ORD-001"
            && event.ipn.transaction_id == 12345
            && event.ipn.status == PaymentStatus::Finished
            && event.ipn.currency == Some(Currency::Huf)
            && event.ipn.total == Some(Decimal::from(1500))
            && event.ipn.finish_date.as_deref() == Some("2026-02-10T12:00:00+01:00")
            && event.ipn.merchant.as_deref() == Some("TEST_HUF_MERCHANT")
    });
}

#[laravel::test(app = create)]
async fn each_status_dispatches_its_event_after_ipn_received(app: Application) {
    let events = event::fake();

    for status in [
        "FINISHED",
        "AUTHORIZED",
        "NOTAUTHORIZED",
        "CANCELLED",
        "TIMEOUT",
        "REFUND",
    ] {
        post_ipn(&app, &payload(status)).await.assert_ok();
    }

    events.assert_dispatched_times::<IpnReceived>(6);
    events.assert_dispatched_where::<PaymentSucceeded>(|event| {
        event.ipn.status == PaymentStatus::Finished
    });
    events.assert_dispatched_where::<PaymentAuthorized>(|event| {
        event.ipn.status == PaymentStatus::Authorized
    });
    events.assert_dispatched_where::<PaymentFailed>(|event| {
        event.ipn.status == PaymentStatus::NotAuthorized
    });
    events.assert_dispatched_where::<PaymentCancelled>(|event| {
        event.ipn.status == PaymentStatus::Cancelled
    });
    events.assert_dispatched_where::<PaymentTimedOut>(|event| {
        event.ipn.status == PaymentStatus::Timeout
    });
    events.assert_dispatched_where::<PaymentRefunded>(|event| {
        event.ipn.status == PaymentStatus::Refund
    });

    events.assert_dispatched_times::<PaymentSucceeded>(1);
    events.assert_dispatched_times::<PaymentRefunded>(1);
}

#[laravel::test(app = create)]
async fn a_status_without_an_event_of_its_own_only_dispatches_ipn_received(app: Application) {
    let events = event::fake();

    post_ipn(&app, &payload("INPAYMENT")).await.assert_ok();
    post_ipn(&app, &payload("SETTLED")).await.assert_ok();

    events.assert_dispatched_times::<IpnReceived>(2);
    events.assert_dispatched_where::<IpnReceived>(|event| {
        event.ipn.status == PaymentStatus::Unknown("SETTLED".to_owned())
    });
    events.assert_not_dispatched::<PaymentSucceeded>();
    events.assert_not_dispatched::<PaymentFailed>();
}

#[laravel::test(app = create)]
async fn an_ipn_without_a_currency_is_verified_by_its_merchant(app: Application) {
    let events = event::fake();

    // The shape of the IPN in SimplePay's developer documentation.
    let response = post_ipn(
        &app,
        &json!({
            "salt": "223G0O18VAqdLhQYbJz73adT36YzLtak",
            "orderRef": "ORD-002",
            "method": "CARD",
            "merchant": "TEST_HUF_MERCHANT",
            "finishDate": "2026-02-10T12:00:00+01:00",
            "paymentDate": "2026-02-10T12:00:00+01:00",
            "transactionId": 67890,
            "status": "FINISHED",
        }),
    )
    .await;

    response.assert_ok();
    assert!(response.header("Signature").is_some());

    events.assert_dispatched_where::<IpnReceived>(|event| {
        event.ipn.order_ref == "ORD-002"
            && event.ipn.transaction_id == 67890
            && event.ipn.currency.is_none()
            && event.ipn.total.is_none()
            && event.ipn.method.as_deref() == Some("CARD")
            && event.ipn.merchant.as_deref() == Some("TEST_HUF_MERCHANT")
    });
}

#[laravel::test(app = create)]
async fn the_ipn_of_a_card_registration_carries_the_card(app: Application) {
    let events = event::fake();

    // The shape of the IPN in SimplePay's card storage documentation.
    post_ipn(
        &app,
        &json!({
            "cardMask": "xxxx-xxxx-xxxx-4193",
            "salt": "ywj9Sn8KLKUct08EApxxQfKWgCSlZZxm",
            "orderRef": "101010515606836609132",
            "method": "CARD",
            "merchant": "TEST_HUF_MERCHANT",
            "finishDate": "2019-06-16T13:15:05+02:00",
            "expiry": "2021-10-31T00:00:00+02:00",
            "paymentDate": "2019-06-16T13:14:21+02:00",
            "transactionId": 99_204_917,
            "status": "FINISHED",
        }),
    )
    .await
    .assert_ok();

    events.assert_dispatched_where::<PaymentSucceeded>(|event| {
        event.ipn.transaction_id == 99_204_917
            && event.ipn.card_mask.as_deref() == Some("xxxx-xxxx-xxxx-4193")
            && event.ipn.expiry.as_deref() == Some("2021-10-31T00:00:00+02:00")
            && event.ipn.payment_date.as_deref() == Some("2019-06-16T13:14:21+02:00")
            && event.ipn.finish_date.as_deref() == Some("2019-06-16T13:15:05+02:00")
            && event.ipn.method.as_deref() == Some("CARD")
    });
}

#[laravel::test(app = create)]
async fn an_ipn_is_verified_with_the_key_of_the_merchant_it_names(app: Application) {
    // The merchant decides, as in the official SDK, even when the IPN names another currency.
    let payload = json!({
        "orderRef": "ORD-004",
        "transactionId": 4,
        "status": "FINISHED",
        "currency": "EUR",
        "merchant": "TEST_HUF_MERCHANT",
    });

    post_ipn(&app, &payload).await.assert_ok();
}

#[laravel::test(app = create)]
async fn an_ipn_that_does_not_verify_is_refused_and_dispatches_nothing(app: Application) {
    let events = event::fake();
    let body = payload("FINISHED").to_string();

    app.post("/simplepay/ipn")
        .header("Content-Type", "application/json")
        .body(body.clone())
        .await
        .assert_status(401);

    app.post("/simplepay/ipn")
        .header("Content-Type", "application/json")
        .header("Signature", "invalid-signature")
        .body(body.clone())
        .await
        .assert_status(401);

    // Signed with the key of another merchant account.
    app.post("/simplepay/ipn")
        .header("Content-Type", "application/json")
        .header("Signature", signature::sign("TEST_EUR_SECRET_KEY", &body))
        .body(body)
        .await
        .assert_status(401);

    // Names neither a currency nor a configured merchant.
    post_ipn(
        &app,
        &json!({"orderRef": "ORD-003", "transactionId": 1, "status": "FINISHED", "merchant": "SOMEONE_ELSE"}),
    )
    .await
    .assert_status(401);

    events.assert_nothing_dispatched();
}

#[laravel::test]
async fn a_failing_listener_fails_the_ipn_so_simplepay_sends_it_again() {
    let app = configure()
        .with_events(|events, _| {
            events.listen(
                async |_event: Event<PaymentSucceeded>| -> laravel::Result<()> {
                    Err(laravel::abort_with(500, "the order couldn't be fulfilled"))
                },
            );
        })
        .create();

    post_ipn(&app, &payload("FINISHED"))
        .await
        .assert_status(500);
    post_ipn(&app, &payload("CANCELLED")).await.assert_ok();
}

#[laravel::test(app = create)]
async fn handle_ipn_reads_a_verified_ipn_in_a_route_of_your_own(app: Application) {
    let simplepay = app.resolve::<SimplePay>().await;
    let payment = simplepay.payment();

    let body = payload("AUTHORIZED").to_string();
    let signature = signature::sign(HUF_KEY, &body);

    let ipn = payment.handle_ipn(body.as_bytes(), &signature).unwrap();

    assert_eq!(ipn.order_ref, "ORD-001");
    assert_eq!(ipn.status, PaymentStatus::Authorized);

    assert!(matches!(
        payment.handle_ipn(body.as_bytes(), "invalid-signature"),
        Err(Error::InvalidSignature)
    ));

    let anonymous =
        json!({"orderRef": "ORD-001", "transactionId": 1, "status": "FINISHED"}).to_string();
    let error = payment
        .handle_ipn(anonymous.as_bytes(), &signature::sign(HUF_KEY, &anonymous))
        .unwrap_err();

    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert_eq!(
        error.to_string(),
        "IPN body must contain currency or merchant"
    );
}
