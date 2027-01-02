use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use super::secret::Secret;
use crate::{Address, Currency, Item};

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
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<Address>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "rust_decimal::serde::float_option::serialize"
    )]
    shipping_cost: Option<Decimal>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "rust_decimal::serde::float_option::serialize"
    )]
    discount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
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
            items: None,
            invoice: None,
            delivery: None,
            shipping_cost: None,
            discount: None,
            customer: None,
            three_ds_req_auth_method: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    default_setters! {
        /// The two-letter code of the customer's language.
        language: String,
    }

    setters! {
        /// How long the payment stays open, instead of the configured timeout.
        timeout: Duration,
        /// The billing address.
        invoice: Address,
        /// The delivery address.
        delivery: Address,
        /// The shipping cost, which SimplePay adds to the amount to pay.
        shipping_cost: Decimal,
        /// The discount, which SimplePay takes off the amount to pay.
        discount: Decimal,
        /// The customer's name, when it differs from the name of the billing address.
        customer: String,
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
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
