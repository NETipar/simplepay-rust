use rust_decimal::Decimal;
use serde::Serialize;

use super::secret::Secret;
use crate::{Address, BrowserData, Currency, Item, PaymentMethod, TransactionType};

/// A OneClick payment with a stored card, for
/// [`CardStorageService::do_payment`](crate::CardStorageService::do_payment).
///
/// ```
/// use netipar_simplepay::{CardStorageDoRequest, Currency};
///
/// let request = CardStorageDoRequest::new(
///     Currency::Huf,
///     "502272810",
///     "ORDER-124",
///     1500,
///     "customer@example.com",
///     "https://example.com/simplepay/back",
/// )
/// .card_secret("the-customers-secret")
/// .three_ds_req_auth_method("02");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardStorageDoRequest {
    pub(crate) currency: Currency,
    card_id: String,
    order_ref: String,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    customer_email: String,
    url: String,
    methods: [PaymentMethod; 1],
    #[serde(rename = "type")]
    transaction_type: TransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    card_secret: Option<Secret>,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    browser: Option<BrowserData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    legacy_recurring: Option<bool>,
}

impl CardStorageDoRequest {
    /// A customer-initiated payment of `total` with the stored card `card_id`, which is the
    /// transaction identifier of the card's registration. `url` is where SimplePay sends the
    /// customer back after a 3DS challenge.
    #[must_use]
    pub fn new(
        currency: Currency,
        card_id: impl Into<String>,
        order_ref: impl Into<String>,
        total: impl Into<Decimal>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            card_id: card_id.into(),
            order_ref: order_ref.into(),
            total: total.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            methods: [PaymentMethod::Card],
            transaction_type: TransactionType::Cit,
            items: None,
            card_secret: None,
            three_ds_req_auth_method: None,
            browser: None,
            customer: None,
            invoice: None,
            legacy_recurring: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// The secret the customer gave when the card was stored.
    #[must_use]
    pub fn card_secret(mut self, card_secret: impl Into<String>) -> Self {
        self.card_secret = Some(Secret::new(card_secret));
        self
    }

    default_setters! {
        /// Who starts the transaction, sent as `type`. A request is customer-initiated unless you
        /// set it.
        transaction_type: TransactionType,
    }

    setters! {
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
        /// The customer's browser data for the issuer's 3DS check.
        browser: BrowserData,
        /// The customer's name.
        customer: String,
        /// The billing address.
        invoice: Address,
        /// Marks the payment as recurring. Send it when the card was registered with
        /// `legacy_recurring`. Sent as `legacyRecurring`.
        legacy_recurring: bool,
    }
}

/// A recurring payment with a token of a card registration, for
/// [`CardStorageService::do_recurring`](crate::CardStorageService::do_recurring).
///
/// ```
/// use netipar_simplepay::{Currency, RecurringRequest, TransactionType};
///
/// let request = RecurringRequest::new(
///     Currency::Huf,
///     "SPT-1",
///     "SUBSCRIPTION-2026-12",
///     9900,
///     "customer@example.com",
///     "https://example.com/simplepay/back",
///     TransactionType::Mit,
/// );
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurringRequest {
    pub(crate) currency: Currency,
    token: Secret,
    order_ref: String,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    customer_email: String,
    url: String,
    methods: [PaymentMethod; 1],
    #[serde(rename = "type")]
    transaction_type: TransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
}

impl RecurringRequest {
    /// A payment of `total` with `token`, one of the recurring tokens the card registration
    /// returned.
    #[must_use]
    pub fn new(
        currency: Currency,
        token: impl Into<String>,
        order_ref: impl Into<String>,
        total: impl Into<Decimal>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
        transaction_type: TransactionType,
    ) -> Self {
        Self {
            currency,
            token: Secret::new(token),
            order_ref: order_ref.into(),
            total: total.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            methods: [PaymentMethod::Card],
            transaction_type,
            items: None,
            three_ds_req_auth_method: None,
            customer: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    setters! {
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
        /// The customer's name.
        customer: String,
    }
}
