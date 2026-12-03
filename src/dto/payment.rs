use std::time::Duration;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::lenient;
use super::secret::Secret;
use crate::{Address, Currency, Item, PaymentMethod, Recurring, RedirectUrls};

/// A payment to start with [`PaymentService::start`](crate::PaymentService::start).
///
/// ```
/// use netipar_simplepay::{Address, Currency, PaymentMethod, PaymentRequest};
///
/// let request = PaymentRequest::new(
///     Currency::Huf,
///     2500,
///     "ORDER-123",
///     "customer@example.com",
///     "HU",
///     "https://example.com/simplepay/back",
/// )
/// .methods([PaymentMethod::Card])
/// .invoice(Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1"));
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    language: String,
    url: String,
    methods: Vec<PaymentMethod>,
    // The service turns it into the moment the payment times out.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    two_step: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    card_secret: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recurring: Option<Recurring>,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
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
}

impl PaymentRequest {
    /// A card payment of `total` in `currency`.
    ///
    /// `order_ref` is your own reference of the order, `language` is the two-letter code of the
    /// payment page's language (such as `HU`), and `url` is where SimplePay sends the customer
    /// back.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        language: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            language: language.into(),
            url: url.into(),
            methods: vec![PaymentMethod::Card],
            timeout: None,
            invoice: None,
            delivery: None,
            items: None,
            two_step: None,
            card_secret: None,
            recurring: None,
            three_ds_req_auth_method: None,
            shipping_cost: None,
            discount: None,
            customer: None,
            urls: None,
        }
    }

    /// The ways the customer may pay. A request offers the card alone unless you set them.
    #[must_use]
    pub fn methods(mut self, methods: impl IntoIterator<Item = PaymentMethod>) -> Self {
        self.methods = methods.into_iter().collect();
        self
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// The secret the customer gives when the payment stores their card for OneClick payments.
    #[must_use]
    pub fn card_secret(mut self, card_secret: impl Into<String>) -> Self {
        self.card_secret = Some(Secret::new(card_secret));
        self
    }

    setters! {
        /// How long the payment stays open, instead of the configured timeout.
        timeout: Duration,
        /// The billing address.
        invoice: Address,
        /// The delivery address.
        delivery: Address,
        /// Whether the payment is two-step. `true` only reserves the amount until you finish the
        /// payment; `false` charges it at once, even on a two-step merchant account.
        two_step: bool,
        /// The terms of a recurring card registration.
        recurring: Recurring,
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
        /// The shipping cost, which SimplePay adds to the amount to pay.
        shipping_cost: Decimal,
        /// The discount, which SimplePay takes off the amount to pay.
        discount: Decimal,
        /// The customer's name, when it differs from the name of the billing address.
        customer: String,
        /// A URL for each outcome of the payment. SimplePay ignores the single `url` when they
        /// are set.
        urls: RedirectUrls,
    }
}

/// What SimplePay answers when a payment starts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PaymentResponse {
    /// The identifier SimplePay gave the transaction.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// The payment page to send the customer to.
    pub payment_url: String,

    /// When the payment times out. A Request to Pay start has none.
    #[serde(default)]
    pub timeout: Option<String>,

    /// The recurring tokens of a card registration. They become usable once the payment
    /// succeeds.
    #[serde(default)]
    pub tokens: Vec<String>,
}
