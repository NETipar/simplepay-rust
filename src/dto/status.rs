use serde::Deserialize;

use super::lenient;
use crate::PaymentStatus;

/// The current status of a transaction, from
/// [`PaymentService::status`](crate::PaymentService::status).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StatusResponse {
    /// The transaction's identifier.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// Your own reference of the order.
    pub order_ref: String,

    /// The transaction's status.
    pub status: PaymentStatus,

    /// Whether the status is final and won't change any more.
    pub end_state: bool,

    /// The merchant account the transaction belongs to.
    pub merchant: String,
}
