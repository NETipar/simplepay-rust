use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use crate::{Address, Currency, Item, RedirectUrls};

/// An instant payment (EAM, known as qvik) to start with
/// [`PaymentService::start_eam`](crate::PaymentService::start_eam).
///
/// ```
/// use netipar_simplepay::{Currency, EamStartRequest};
///
/// // A QR code and a deeplink.
/// let request = EamStartRequest::new(
///     Currency::Huf,
///     3000,
///     "ORDER-EAM-001",
///     "customer@example.com",
///     "https://example.com/simplepay/back",
/// )
/// .eam_type(4);
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EamStartRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    // Left out when empty: `may_select_email` lets the customer give it on the payment page.
    #[serde(skip_serializing_if = "String::is_empty")]
    customer_email: String,
    url: String,
    language: String,
    eam_type: u8,
    // The service turns it into the moment the payment times out.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    two_step: Option<bool>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    urls: Option<RedirectUrls>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_email: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_invoice: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_delivery: Option<Vec<String>>,
}

impl EamStartRequest {
    /// An instant payment of `total`, started with a QR code and a Hungarian payment page.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            language: "HU".to_owned(),
            eam_type: 1,
            timeout: None,
            items: None,
            invoice: None,
            delivery: None,
            two_step: None,
            shipping_cost: None,
            discount: None,
            customer: None,
            urls: None,
            may_select_email: None,
            may_select_invoice: None,
            may_select_delivery: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// Lets the customer give a delivery address on the payment page, when you don't know it.
    /// List the two-letter codes of every country you deliver to; the customer chooses from them.
    #[must_use]
    pub fn may_select_delivery(
        mut self,
        countries: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.may_select_delivery = Some(countries.into_iter().map(Into::into).collect());
        self
    }

    /// How the customer starts the payment: `1` QR code, `2` deeplink, `3` NFC, `4` QR code and
    /// deeplink, `5` QR code and NFC, `6` deeplink and NFC, `7` all three.
    #[must_use]
    pub fn eam_type(mut self, eam_type: u8) -> Self {
        self.eam_type = eam_type;
        self
    }

    default_setters! {
        /// The two-letter code of the payment page's language.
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
        /// Whether the payment is two-step. `true` only reserves the amount until you finish the
        /// payment; `false` charges it at once, even on a two-step merchant account.
        two_step: bool,
        /// A URL for each outcome of the payment. SimplePay ignores the single `url` when they
        /// are set.
        urls: RedirectUrls,
        /// Lets the customer give their email address on the payment page, when you don't know
        /// it. Start the request with an empty email address then.
        may_select_email: bool,
        /// Lets the customer give their billing data on the payment page, when you don't know it.
        may_select_invoice: bool,
    }
}
