use rust_decimal::Decimal;
use serde::Serialize;

use super::secret::Secret;
use crate::{Address, BrowserData, Currency, Item, TransactionType};

/// The card data your own page collected. Its `Debug` output hides everything but the holder.
///
/// ```
/// use netipar_simplepay::CardData;
///
/// let card = CardData::new("4908366099900425", "0130", "123").holder("John Doe");
///
/// assert!(!format!("{card:?}").contains("4908366099900425"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CardData {
    number: Secret,
    expiry: Secret,
    cvc: Secret,
    #[serde(skip_serializing_if = "Option::is_none")]
    holder: Option<String>,
}

impl CardData {
    /// A card with its number, its expiry (such as `0130`), and its verification code.
    #[must_use]
    pub fn new(
        number: impl Into<String>,
        expiry: impl Into<String>,
        cvc: impl Into<String>,
    ) -> Self {
        Self {
            number: Secret::new(number),
            expiry: Secret::new(expiry),
            cvc: Secret::new(cvc),
            holder: None,
        }
    }

    setters! {
        /// The cardholder's name.
        holder: String,
    }
}

/// A payment with card data your own page collected, for
/// [`AutoPaymentService::auto`](crate::AutoPaymentService::auto).
///
/// ```
/// use netipar_simplepay::{AutoPaymentRequest, CardData, Currency, TransactionType};
///
/// let request = AutoPaymentRequest::new(
///     Currency::Huf,
///     1500,
///     "ORDER-125",
///     "customer@example.com",
///     CardData::new("4908366099900425", "0130", "123"),
///     TransactionType::Cit,
/// )
/// .url("https://example.com/simplepay/back")
/// .three_ds_req_auth_method("02");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoPaymentRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    card_data: CardData,
    #[serde(rename = "type")]
    transaction_type: TransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    browser: Option<BrowserData>,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
}

impl AutoPaymentRequest {
    /// A payment of `total` with the given card.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        card_data: CardData,
        transaction_type: TransactionType,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            card_data,
            transaction_type,
            browser: None,
            three_ds_req_auth_method: None,
            url: None,
            language: None,
            customer: None,
            invoice: None,
            delivery: None,
            items: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    setters! {
        /// The customer's browser data for the issuer's 3DS check.
        browser: BrowserData,
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
        /// Where SimplePay sends the customer back after a 3DS challenge.
        url: String,
        /// The two-letter code of the customer's language, such as `HU`.
        language: String,
        /// The customer's name.
        customer: String,
        /// The billing address.
        invoice: Address,
        /// The delivery address.
        delivery: Address,
    }
}
