use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::lenient;
use crate::Currency;

/// Finishes a two-step payment with [`PaymentService::finish`](crate::PaymentService::finish).
///
/// ```
/// use netipar_simplepay::{Currency, FinishRequest};
///
/// // Charges 20 000 of the 25 400 forints the payment reserved.
/// let request = FinishRequest::new(Currency::Huf, 502_272_810, "ORDER-123", 20_000, 25_400);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishRequest {
    pub(crate) currency: Currency,
    transaction_id: u64,
    order_ref: String,
    #[serde(
        rename = "approveTotal",
        serialize_with = "rust_decimal::serde::float::serialize"
    )]
    amount: Decimal,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    original_total: Decimal,
}

impl FinishRequest {
    /// Charges `amount` of the `original_total` the payment reserved. SimplePay releases the
    /// rest.
    #[must_use]
    pub fn new(
        currency: Currency,
        transaction_id: u64,
        order_ref: impl Into<String>,
        amount: impl Into<Decimal>,
        original_total: impl Into<Decimal>,
    ) -> Self {
        Self {
            currency,
            transaction_id,
            order_ref: order_ref.into(),
            amount: amount.into(),
            original_total: original_total.into(),
        }
    }
}

/// What SimplePay answers when a two-step payment is finished.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct FinishResponse {
    /// The transaction's identifier.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// The amount charged, which SimplePay calls `approveTotal`.
    #[serde(rename = "approveTotal")]
    pub total: Decimal,
}
