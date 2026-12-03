use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::lenient;
use crate::Currency;

/// Refunds a payment with [`PaymentService::refund`](crate::PaymentService::refund).
///
/// ```
/// use netipar_simplepay::{Currency, RefundRequest};
///
/// let request = RefundRequest::new(Currency::Huf, 502_272_810, "ORDER-123", 1000);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundRequest {
    pub(crate) currency: Currency,
    transaction_id: u64,
    order_ref: String,
    #[serde(
        rename = "refundTotal",
        serialize_with = "rust_decimal::serde::float::serialize"
    )]
    amount: Decimal,
}

impl RefundRequest {
    /// Refunds `amount` of the transaction, which may be less than what the customer paid.
    #[must_use]
    pub fn new(
        currency: Currency,
        transaction_id: u64,
        order_ref: impl Into<String>,
        amount: impl Into<Decimal>,
    ) -> Self {
        Self {
            currency,
            transaction_id,
            order_ref: order_ref.into(),
            amount: amount.into(),
        }
    }
}

/// What SimplePay answers to a refund.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RefundResponse {
    /// The transaction's identifier.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// What is left of the payment after the refund.
    pub remaining_total: Decimal,
}
