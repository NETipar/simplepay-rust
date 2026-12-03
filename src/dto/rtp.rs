use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use super::secret::Secret;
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
    // Left out when empty: `may_select_email` lets the customer give it on the payment page.
    #[serde(skip_serializing_if = "String::is_empty")]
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
    delivery: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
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
    additional_info: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    urls: Option<RedirectUrls>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_email: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_invoice: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_select_delivery: Option<Vec<String>>,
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
            delivery: None,
            items: None,
            shipping_cost: None,
            discount: None,
            additional_info: None,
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
        /// The delivery address.
        delivery: Address,
        /// The shipping cost, which SimplePay adds to the amount to pay.
        shipping_cost: Decimal,
        /// The discount, which SimplePay takes off the amount to pay.
        discount: Decimal,
        /// The announcement shown with the bank transfer.
        additional_info: String,
        /// A URL for each outcome, including `pending`. SimplePay ignores the single `url` when
        /// they are set.
        urls: RedirectUrls,
        /// Lets the customer give their email address on the payment page, when you don't know
        /// it. Start the request with an empty email address then.
        may_select_email: bool,
        /// Lets the customer give their billing data on the payment page, when you don't know it.
        may_select_invoice: bool,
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
    customer_bank_account: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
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
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delivery: Option<Address>,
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
            items: None,
            shipping_cost: None,
            discount: None,
            invoice: None,
            delivery: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// The customer's bank account number, when you know it.
    #[must_use]
    pub fn customer_bank_account(mut self, account: impl Into<String>) -> Self {
        self.customer_bank_account = Some(Secret::new(account));
        self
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
        /// The shipping cost, which SimplePay adds to the amount to pay.
        shipping_cost: Decimal,
        /// The discount, which SimplePay takes off the amount to pay.
        discount: Decimal,
        /// The billing address.
        invoice: Address,
        /// The delivery address.
        delivery: Address,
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
/// // Gives back 15 forints of a request of 25.
/// let request = RtpRefundRequest::new(Currency::Huf, "102264132", 15, 25);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpRefundRequest {
    pub(crate) currency: Currency,
    #[serde(skip_serializing_if = "Option::is_none")]
    transaction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order_ref: Option<String>,
    #[serde(
        rename = "refundTotal",
        serialize_with = "rust_decimal::serde::float::serialize"
    )]
    amount: Decimal,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    original_total: Decimal,
}

impl RtpRefundRequest {
    /// Refunds `amount` of the transaction with the given SimplePay identifier.
    ///
    /// `original_total` is the amount the payment request was started with. SimplePay refuses a
    /// refund without it, with the error code `5020`.
    #[must_use]
    pub fn new(
        currency: Currency,
        transaction_id: impl Into<String>,
        amount: impl Into<Decimal>,
        original_total: impl Into<Decimal>,
    ) -> Self {
        Self {
            currency,
            transaction_id: Some(transaction_id.into()),
            order_ref: None,
            amount: amount.into(),
            original_total: original_total.into(),
        }
    }

    /// Refunds `amount` of the transaction with the given order reference of yours, instead of
    /// its identifier. `original_total` is the amount the payment request was started with.
    #[must_use]
    pub fn for_order(
        currency: Currency,
        order_ref: impl Into<String>,
        amount: impl Into<Decimal>,
        original_total: impl Into<Decimal>,
    ) -> Self {
        Self {
            currency,
            transaction_id: None,
            order_ref: Some(order_ref.into()),
            amount: amount.into(),
            original_total: original_total.into(),
        }
    }
}

/// Names a payment request for [`RtpService::reverse`](crate::RtpService::reverse).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RtpRef {
    /// The transaction with this SimplePay identifier.
    Transaction(String),
    /// The transaction with this order reference of yours.
    OrderRef(String),
}

/// What a Request to Pay query looks for, with [`RtpService::query`](crate::RtpService::query).
///
/// ```
/// use netipar_simplepay::RtpQuery;
///
/// // One transaction, with its details and its refunds.
/// let query = RtpQuery::transaction("168867693").detailed(true).refunds(true);
///
/// // Every payment request sent to a customer in a period.
/// let query = RtpQuery::customer_email("customer@example.com")
///     .from("2026-12-01T00:00:00+01:00")
///     .until("2026-12-31T23:59:59+01:00");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RtpQuery {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    transaction_ids: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    order_refs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    package_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer_bank_account: Option<Secret>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detailed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refunds: Option<bool>,
}

impl RtpQuery {
    fn empty() -> Self {
        Self {
            transaction_ids: Vec::new(),
            order_refs: Vec::new(),
            package_ref: None,
            customer_email: None,
            customer_bank_account: None,
            from: None,
            until: None,
            detailed: None,
            refunds: None,
        }
    }

    /// The transaction with this SimplePay identifier.
    #[must_use]
    pub fn transaction(transaction_id: impl Into<String>) -> Self {
        Self {
            transaction_ids: vec![transaction_id.into()],
            ..Self::empty()
        }
    }

    /// The transaction with this order reference of yours.
    #[must_use]
    pub fn order_ref(order_ref: impl Into<String>) -> Self {
        Self {
            order_refs: vec![order_ref.into()],
            ..Self::empty()
        }
    }

    /// Every transaction of the batch with this package reference.
    #[must_use]
    pub fn package(package_ref: impl Into<String>) -> Self {
        Self {
            package_ref: Some(package_ref.into()),
            ..Self::empty()
        }
    }

    /// The transactions of the customer with this email address.
    #[must_use]
    pub fn customer_email(email: impl Into<String>) -> Self {
        Self {
            customer_email: Some(email.into()),
            ..Self::empty()
        }
    }

    /// The transactions of the customer with this bank account number.
    #[must_use]
    pub fn customer_bank_account(account: impl Into<String>) -> Self {
        Self {
            customer_bank_account: Some(Secret::new(account)),
            ..Self::empty()
        }
    }

    setters! {
        /// Only transactions from this ISO 8601 moment on.
        from: String,
        /// Only transactions until this ISO 8601 moment.
        until: String,
        /// Whether the response carries the details of each transaction.
        detailed: bool,
        /// Whether the response carries the refunds started on each transaction.
        refunds: bool,
    }
}
