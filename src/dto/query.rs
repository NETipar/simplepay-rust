use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;

use super::lenient;
use crate::{Currency, Error, PaymentStatus};

/// A transaction with its details, from [`PaymentService::query`](crate::PaymentService::query).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct QueryResponse {
    /// The transaction's identifier.
    pub transaction_id: u64,

    /// Your own reference of the order.
    pub order_ref: String,

    /// The transaction's status.
    pub status: PaymentStatus,

    /// The amount of the payment.
    pub total: Decimal,

    /// The currency of the payment.
    pub currency: Currency,

    /// The merchant account the transaction belongs to.
    pub merchant: String,

    /// What is left of the payment after refunds.
    pub remaining_total: Option<Decimal>,

    /// When the customer paid.
    pub payment_date: Option<String>,

    /// When the transaction finished.
    pub finish_date: Option<String>,

    /// How the customer paid, such as `CARD`.
    pub method: Option<String>,
}

impl QueryResponse {
    /// Reads the first transaction of a query response. A transaction that doesn't name its
    /// currency or merchant has the ones the query was sent for.
    pub(crate) fn from_response(
        response: Value,
        currency: Currency,
        merchant: &str,
    ) -> Result<Self, Error> {
        let response: Response = serde_json::from_value(response)?;

        let transaction = response
            .transactions
            .into_iter()
            .next()
            .ok_or(Error::TransactionNotFound)?;

        Ok(Self {
            transaction_id: transaction.transaction_id,
            order_ref: transaction.order_ref,
            status: transaction.status,
            total: transaction.total,
            currency: transaction
                .currency
                .or(response.currency)
                .unwrap_or(currency),
            merchant: transaction
                .merchant
                .or(response.merchant)
                .unwrap_or_else(|| merchant.to_owned()),
            remaining_total: transaction.remaining_total,
            payment_date: transaction.payment_date,
            finish_date: transaction.finish_date,
            method: transaction.method,
        })
    }
}

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    transactions: Vec<Entry>,
    #[serde(default)]
    currency: Option<Currency>,
    #[serde(default)]
    merchant: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(deserialize_with = "lenient::u64")]
    transaction_id: u64,
    order_ref: String,
    status: PaymentStatus,
    total: Decimal,
    #[serde(default)]
    currency: Option<Currency>,
    #[serde(default)]
    merchant: Option<String>,
    #[serde(default)]
    remaining_total: Option<Decimal>,
    #[serde(default)]
    payment_date: Option<String>,
    #[serde(default)]
    finish_date: Option<String>,
    #[serde(default)]
    method: Option<String>,
}
