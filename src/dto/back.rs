use rust_decimal::Decimal;
use serde::Deserialize;

use super::lenient;
use crate::BackEvent;

/// What SimplePay tells your application when it sends the customer back from the payment page,
/// read from the `r` query parameter by
/// [`PaymentService::handle_back`](crate::PaymentService::handle_back).
///
/// It says what happened on the payment page, not whether the money arrived: fulfil the order
/// when the IPN arrives, or after a `status` or `query` call.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct BackResponse {
    /// What happened on the payment page.
    #[serde(rename = "e")]
    pub event: BackEvent,

    /// The transaction's identifier.
    #[serde(rename = "t", deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// Your own reference of the order.
    #[serde(rename = "o")]
    pub order_ref: String,

    /// The merchant account the transaction belongs to.
    #[serde(rename = "m", default)]
    pub merchant: Option<String>,

    /// The amount of the payment, when SimplePay sends it.
    #[serde(default)]
    pub total: Option<Decimal>,
}
