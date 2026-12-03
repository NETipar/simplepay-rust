use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use super::secret::Secret;
use crate::Currency;

/// An Apple Pay session to start with
/// [`PaymentService::start_apple_pay`](crate::PaymentService::start_apple_pay).
///
/// ```
/// use netipar_simplepay::{ApplePayStartRequest, Currency};
///
/// let request = ApplePayStartRequest::new(
///     Currency::Huf,
///     1500,
///     "ORDER-AP-001",
///     "customer@example.com",
///     "https://example.com/simplepay/back",
///     "shop.example.com",
/// );
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplePayStartRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    url: String,
    domain: String,
    language: String,
    // The service turns it into the moment the payment times out.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
}

impl ApplePayStartRequest {
    /// An Apple Pay payment of `total`. `domain` is the fully qualified domain name registered
    /// for Apple Pay at SimplePay.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
        domain: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            domain: domain.into(),
            language: "HU".to_owned(),
            timeout: None,
        }
    }

    default_setters! {
        /// The two-letter code of the customer's language.
        language: String,
    }

    setters! {
        /// How long the payment stays open, instead of the configured timeout.
        timeout: Duration,
    }
}

/// Completes an Apple Pay payment with the token Apple Pay gave the page, for
/// [`PaymentService::do_apple_pay`](crate::PaymentService::do_apple_pay).
///
/// ```
/// use netipar_simplepay::{ApplePayDoRequest, Currency};
///
/// let request = ApplePayDoRequest::new(Currency::Huf, 581_841_992, "ORDER-AP-001", "token-from-the-page");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplePayDoRequest {
    pub(crate) currency: Currency,
    transaction_id: u64,
    order_ref: String,
    #[serde(rename = "applePayToken")]
    token: Secret,
}

impl ApplePayDoRequest {
    /// Completes the session `transaction_id` with the Apple Pay token, sent as `applePayToken`.
    #[must_use]
    pub fn new(
        currency: Currency,
        transaction_id: u64,
        order_ref: impl Into<String>,
        token: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            transaction_id,
            order_ref: order_ref.into(),
            token: Secret::new(token),
        }
    }
}
