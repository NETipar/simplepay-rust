//! The back URL: reading what SimplePay appends to it, and the route that receives the customer.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use laravel::testing::prelude::*;
use netipar_simplepay::{BackEvent, BackResponder, BackResponse, Error, SimplePay, signature};
use serde_json::Value;

mod common;

use common::{HUF_KEY, configure, create};

/// The `r` and `s` parameters SimplePay would append for a result, signed with `secret_key`.
fn parameters(result: &Value, secret_key: &str) -> (String, String) {
    let json = result.to_string();

    (STANDARD.encode(&json), signature::sign(secret_key, &json))
}

fn result(event: &str) -> Value {
    json!({"r": 0, "t": 12345, "e": event, "m": "TEST_HUF_MERCHANT", "o": "ORD-001"})
}

/// The path of the back route with the parameters percent-encoded, as a browser sends them.
fn back_path(r: &str, s: &str) -> String {
    let encode = |value: &str| {
        value
            .replace('+', "%2B")
            .replace('/', "%2F")
            .replace('=', "%3D")
    };

    format!("/simplepay/back?r={}&s={}", encode(r), encode(s))
}

#[laravel::test(app = create)]
async fn handle_back_reads_a_verified_result(app: Application) {
    let simplepay = app.resolve::<SimplePay>().await;
    let (r, s) = parameters(&result("SUCCESS"), HUF_KEY);

    let back = simplepay.payment().handle_back(&r, &s).unwrap();

    assert_eq!(back.event, BackEvent::Success);
    assert_eq!(back.transaction_id, 12345);
    assert_eq!(back.order_ref, "ORD-001");
    assert_eq!(back.merchant.as_deref(), Some("TEST_HUF_MERCHANT"));
    assert_eq!(back.total, None);
}

/// The example of SimplePay's developer documentation (section 3.12): the back URL of a payment
/// of the public sandbox merchant `PUBLICTESTHUF`, whose key the documentation publishes.
#[laravel::test]
async fn handle_back_reads_the_example_of_the_official_documentation() {
    let app = configure()
        .with_envs([
            ("SIMPLEPAY_HUF_MERCHANT", "PUBLICTESTHUF"),
            (
                "SIMPLEPAY_HUF_SECRET_KEY",
                "FxDa5w314kLlNseq2sKuVwaqZshZT5d6",
            ),
        ])
        .create();

    let simplepay = app.resolve::<SimplePay>().await;

    let back = simplepay
        .payment()
        .handle_back(
            "eyJyIjowLCJ0Ijo5OTg0NDk0MiwiZSI6IlNVQ0NFU1MiLCJtIjoiUFVCTElDVEVTVEhVRiIsIm8iOiIxMDEwMTA1MTU2ODAyOTI0ODI2MDAifQ==",
            "El/nvex9TjgjuORI63gEu5I5miGo4CSAD5lmEpKIxp7WuVRq6bBeh1QdyEvVGSsi",
        )
        .unwrap();

    assert_eq!(back.event, BackEvent::Success);
    assert_eq!(back.transaction_id, 99_844_942);
    assert_eq!(back.order_ref, "101010515680292482600");
    assert_eq!(back.merchant.as_deref(), Some("PUBLICTESTHUF"));
}

#[laravel::test(app = create)]
async fn handle_back_reads_every_event(app: Application) {
    let simplepay = app.resolve::<SimplePay>().await;

    let events = [
        ("SUCCESS", BackEvent::Success),
        ("FAIL", BackEvent::Fail),
        ("CANCEL", BackEvent::Cancel),
        ("TIMEOUT", BackEvent::Timeout),
        ("PENDING", BackEvent::Pending),
        ("EXPIRED", BackEvent::Unknown("EXPIRED".to_owned())),
    ];

    for (text, event) in events {
        let (r, s) = parameters(&result(text), HUF_KEY);

        assert_eq!(
            simplepay.payment().handle_back(&r, &s).unwrap().event,
            event
        );
    }
}

#[laravel::test(app = create)]
async fn handle_back_refuses_what_does_not_verify(app: Application) {
    let simplepay = app.resolve::<SimplePay>().await;
    let payment = simplepay.payment();

    let (r, s) = parameters(&result("SUCCESS"), HUF_KEY);

    let not_base64 = payment.handle_back("not-valid-base64!!!", &s).unwrap_err();
    assert!(matches!(not_base64, Error::Malformed(_)), "{not_base64}");
    assert_eq!(
        not_base64.to_string(),
        "Invalid base64 in back response r parameter"
    );

    let not_json = payment
        .handle_back(&STANDARD.encode("not-json"), &s)
        .unwrap_err();
    assert!(matches!(not_json, Error::Json(_)), "{not_json}");

    assert!(matches!(
        payment.handle_back(&r, "wrong-signature"),
        Err(Error::InvalidSignature)
    ));

    // Signed with the key of another merchant account.
    let (r, s) = parameters(&result("SUCCESS"), "TEST_EUR_SECRET_KEY");
    assert!(matches!(
        payment.handle_back(&r, &s),
        Err(Error::InvalidSignature)
    ));

    let (r, s) = parameters(
        &json!({"t": 12345, "e": "SUCCESS", "m": "SOMEONE_ELSE", "o": "ORD-001"}),
        HUF_KEY,
    );
    assert!(matches!(
        payment.handle_back(&r, &s),
        Err(Error::UnknownMerchant(merchant)) if merchant == "SOMEONE_ELSE"
    ));
}

#[laravel::test(app = create)]
async fn the_back_route_redirects_home_by_default(app: Application) {
    let (r, s) = parameters(&result("SUCCESS"), HUF_KEY);

    app.get(back_path(&r, &s)).await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_application_decides_what_the_customer_sees() {
    let app = configure()
        .with_services(|services| {
            services.instance(BackResponder::new(
                async |_request: Request, back: BackResponse| match back.event {
                    BackEvent::Success => {
                        Redirect::to(format!("/orders/{}/thanks", back.order_ref))
                    }
                    _ => Redirect::to(format!("/orders/{}/retry", back.order_ref)),
                },
            ));
        })
        .create();

    let (r, s) = parameters(&result("SUCCESS"), HUF_KEY);
    app.get(back_path(&r, &s))
        .await
        .assert_redirect_to("/orders/ORD-001/thanks");

    let (r, s) = parameters(&result("CANCEL"), HUF_KEY);
    app.get(back_path(&r, &s))
        .await
        .assert_redirect_to("/orders/ORD-001/retry");
}

#[laravel::test(app = create)]
async fn the_back_route_refuses_parameters_that_do_not_verify(app: Application) {
    let (r, _) = parameters(&result("SUCCESS"), HUF_KEY);

    app.get(back_path(&r, "wrong-signature"))
        .await
        .assert_status(400);
    app.get(back_path("not-valid-base64!!!", "wrong-signature"))
        .await
        .assert_status(400);

    // Without the parameters the request isn't SimplePay's.
    app.get("/simplepay/back").await.assert_status(400);
}

#[laravel::test(app = create)]
fn an_application_links_to_the_back_route_by_its_handler(_app: Application) {
    let url = route!(netipar_simplepay::back).unwrap();

    assert!(url.ends_with("/simplepay/back"), "{url}");
}
