//! What the tests of the API calls share: a test application and a faked SimplePay API.

// Each test file uses its own subset of these helpers.
#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, FakeResponse, HttpFake};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use netipar_simplepay::{SimplePayServiceProvider, signature};
use serde_json::Value;

pub const HUF_KEY: &str = "TEST_HUF_SECRET_KEY";
pub const EUR_KEY: &str = "TEST_EUR_SECRET_KEY";
pub const SDK_VERSION: &str = "SimplePay_Rust_SDK_2.1_Laravel";

/// An application with a forint and a euro merchant account, in the sandbox.
pub fn configure() -> ApplicationBuilder {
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
}

pub fn create() -> Application {
    configure().create()
}

/// A response as SimplePay sends it: a JSON body with its signature in the header.
pub fn signed(body: &Value, secret_key: &str) -> FakeResponse {
    let json = body.to_string();

    client::response()
        .header("Content-Type", "application/json")
        .header("Signature", &signature::sign(secret_key, &json))
        .body(json)
}

/// A signed response for a test that only looks at the request.
pub fn accepted(secret_key: &str) -> FakeResponse {
    signed(
        &json!({
            "transactionId": 123_456,
            "orderRef": "ORD-1",
            "paymentUrl": "https://sandbox.simplepay.hu/pay/123456",
        }),
        secret_key,
    )
}

/// The URL and the body of the only request sent. See [`sent_all`] for what it checks.
pub fn sent(http: &HttpFake) -> (String, Value) {
    let mut requests = sent_all(http);
    assert_eq!(requests.len(), 1, "exactly one request should be sent");

    requests.remove(0)
}

/// The URL and the body of every request sent, in order.
///
/// Each request must be JSON, signed with the secret key of the merchant its body names, and
/// carry a fresh salt. The salt is left out of the returned bodies, so they compare as a whole.
pub fn sent_all(http: &HttpFake) -> Vec<(String, Value)> {
    http.sent()
        .iter()
        .map(|request| {
            assert_eq!(request.header("Content-Type"), Some("application/json"));

            let mut body: Value = request.json().expect("a JSON body");

            let secret_key = match body["merchant"].as_str() {
                Some("TEST_HUF_MERCHANT") => HUF_KEY,
                Some("TEST_EUR_MERCHANT") => EUR_KEY,
                other => panic!("the request names an unexpected merchant: {other:?}"),
            };
            let signature = request.header("Signature").expect("a signed request");
            assert!(signature::verify(secret_key, request.body(), signature));

            let salt = body
                .as_object_mut()
                .unwrap()
                .remove("salt")
                .expect("a salt");
            let salt = salt.as_str().expect("a text salt");
            assert_eq!(salt.len(), 32);
            assert!(salt.chars().all(|character| character.is_ascii_hexdigit()));

            (request.url().to_owned(), body)
        })
        .collect()
}

/// Noon on 3 December 2026 (UTC), for tests that stop the clock.
pub fn noon() -> Timestamp {
    "2026-12-03T12:00:00Z".parse().unwrap()
}
