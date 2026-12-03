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

/// The result of a 3D Secure check your own system ran before the payment (with its own MPI),
/// sent as `3DSecExternal`. Its `Debug` output hides the identifier and the cryptogram.
///
/// ```
/// use netipar_simplepay::ThreeDsExternal;
///
/// let result = ThreeDsExternal::new("01234567980123456789", "01", "ABCDEF");
///
/// assert!(!format!("{result:?}").contains("ABCDEF"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ThreeDsExternal {
    xid: Secret,
    eci: String,
    cavv: Secret,
}

impl ThreeDsExternal {
    /// The result of a check: `xid` is the identifier generated for the authentication request,
    /// `eci` is the security level of the transaction (the e-commerce indicator), and `cavv` is
    /// the cryptogram that proves the authentication or its attempt.
    #[must_use]
    pub fn new(xid: impl Into<String>, eci: impl Into<String>, cavv: impl Into<String>) -> Self {
        Self {
            xid: Secret::new(xid),
            eci: eci.into(),
            cavv: Secret::new(cavv),
        }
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
    #[serde(rename = "3DSecExternal", skip_serializing_if = "Option::is_none")]
    three_ds_external: Option<ThreeDsExternal>,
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
    pocket: Option<String>,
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
            three_ds_external: None,
            shipping_cost: None,
            discount: None,
            pocket: None,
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
        /// The result of a 3D Secure check your own system ran before the payment.
        three_ds_external: ThreeDsExternal,
        /// The shipping cost, which SimplePay adds to the amount to pay.
        shipping_cost: Decimal,
        /// The discount, which SimplePay takes off the amount to pay.
        discount: Decimal,
        /// The pocket of an OTP SZÉP card. SimplePay no longer needs it, and only accepts `09`.
        pocket: String,
    }
}
