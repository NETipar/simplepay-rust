use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use crate::{Address, Currency, Item, RedirectUrls};

/// A Request to Pay to start with [`RtpService::start`](crate::RtpService::start).
///
/// ```
/// use netipar_simplepay::{Currency, RtpStartRequest};
///
/// let request = RtpStartRequest::new(
///     Currency::Huf,
///     5000,
///     "RTP-001",
///     "customer@example.com",
///     "https://example.com/simplepay/back",
///     "John Doe",
/// )
/// .additional_info("Invoice 42");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpStartRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    url: String,
    customer: String,
    language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    deadline: Option<String>,
    // The service turns it into the deadline when the request names none.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_info: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    urls: Option<RedirectUrls>,
}

impl RtpStartRequest {
    /// How long the customer has to pay when the request sets neither a deadline nor a timeout:
    /// two hours and five minutes, as in the official SDK sample.
    pub const DEFAULT_DEADLINE: Duration = Duration::from_mins(125);

    /// A payment request of `total` to the customer named `customer`.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
        customer: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            customer: customer.into(),
            language: "HU".to_owned(),
            deadline: None,
            timeout: None,
            invoice: None,
            items: None,
            additional_info: None,
            urls: None,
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
        /// The payment deadline, as an ISO 8601 moment.
        deadline: String,
        /// How long the customer has to pay, when the request sets no deadline.
        timeout: Duration,
        /// The billing address.
        invoice: Address,
        /// The announcement shown with the bank transfer.
        additional_info: String,
        /// A URL for each outcome, including `pending`. SimplePay ignores the single `url` when
        /// they are set.
        urls: RedirectUrls,
    }
}

/// One payment request of a batch.
///
/// ```
/// use netipar_simplepay::RtpPayment;
///
/// let payment = RtpPayment::new("RTP-001", 1000, "customer@example.com", "John Doe")
///     .additional_info("Membership fee");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpPayment {
    order_ref: String,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    customer_email: String,
    customer: String,
    language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    deadline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_info: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer_bank_account: Option<String>,
}

impl RtpPayment {
    /// A payment request of `total` to the customer named `customer`.
    #[must_use]
    pub fn new(
        order_ref: impl Into<String>,
        total: impl Into<Decimal>,
        customer_email: impl Into<String>,
        customer: impl Into<String>,
    ) -> Self {
        Self {
            order_ref: order_ref.into(),
            total: total.into(),
            customer_email: customer_email.into(),
            customer: customer.into(),
            language: "HU".to_owned(),
            deadline: None,
            additional_info: None,
            customer_bank_account: None,
        }
    }

    default_setters! {
        /// The two-letter code of the customer's language.
        language: String,
    }

    setters! {
        /// The payment deadline, as an ISO 8601 moment. A payment without one is due in thirty
        /// days.
        deadline: String,
        /// The announcement shown with the bank transfer.
        additional_info: String,
        /// The customer's bank account number, when you know it.
        customer_bank_account: String,
    }
}

/// A batch of payment requests to send with
/// [`RtpService::do_payments`](crate::RtpService::do_payments).
///
/// ```
/// use netipar_simplepay::{Currency, RtpDoRequest, RtpPayment};
///
/// let request = RtpDoRequest::new(
///     Currency::Huf,
///     [
///         RtpPayment::new("RTP-001", 1000, "a@example.com", "Customer A"),
///         RtpPayment::new("RTP-002", 2000, "b@example.com", "Customer B"),
///     ],
/// )
/// .package_ref("PACKAGE-2026-12");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpDoRequest {
    pub(crate) currency: Currency,
    #[serde(skip_serializing_if = "Option::is_none")]
    package_ref: Option<String>,
    #[serde(rename = "transactions")]
    payments: Vec<RtpPayment>,
}

impl RtpDoRequest {
    /// How long the customer has to pay a request of the batch that sets no deadline: thirty
    /// days, as in the official SDK.
    pub const DEFAULT_DEADLINE: Duration = Duration::from_hours(30 * 24);

    /// A batch of payment requests in one currency.
    #[must_use]
    pub fn new(currency: Currency, payments: impl IntoIterator<Item = RtpPayment>) -> Self {
        Self {
            currency,
            package_ref: None,
            payments: payments.into_iter().collect(),
        }
    }

    setters! {
        /// Your own unique reference of the batch. The package generates one when you set none.
        package_ref: String,
    }
}

/// Refunds a Request to Pay with [`RtpService::refund`](crate::RtpService::refund).
///
/// ```
/// use netipar_simplepay::{Currency, RtpRefundRequest};
///
/// let request = RtpRefundRequest::new(Currency::Huf, "102264132", 15).original_total(25);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpRefundRequest {
    pub(crate) currency: Currency,
    transaction_id: String,
    #[serde(
        rename = "refundTotal",
        serialize_with = "rust_decimal::serde::float::serialize"
    )]
    amount: Decimal,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "rust_decimal::serde::float_option::serialize"
    )]
    original_total: Option<Decimal>,
}

impl RtpRefundRequest {
    /// Refunds `amount` of the transaction.
    #[must_use]
    pub fn new(
        currency: Currency,
        transaction_id: impl Into<String>,
        amount: impl Into<Decimal>,
    ) -> Self {
        Self {
            currency,
            transaction_id: transaction_id.into(),
            amount: amount.into(),
            original_total: None,
        }
    }

    setters! {
        /// The original amount of the transaction, as the official SDK sends it.
        original_total: Decimal,
    }
}

/// What a Request to Pay query looks for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RtpQuery {
    /// The transaction with this SimplePay identifier.
    Transaction(String),
    /// The transaction with this order reference of yours.
    OrderRef(String),
    /// Every transaction of the batch with this package reference.
    Package(String),
}
