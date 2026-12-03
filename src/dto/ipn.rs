use rust_decimal::Decimal;
use serde::Deserialize;

use super::lenient;
use crate::{Currency, PaymentStatus};

/// An IPN: the notification SimplePay posts to your application when a transaction's status
/// changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct IpnMessage {
    /// Your own reference of the order.
    pub order_ref: String,

    /// The transaction's identifier.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// The transaction's new status.
    pub status: PaymentStatus,

    /// The currency of the payment. Some notifications leave it out.
    #[serde(default)]
    pub currency: Option<Currency>,

    /// The amount of the payment. Some notifications leave it out.
    #[serde(default)]
    pub total: Option<Decimal>,

    /// When the customer paid.
    #[serde(default)]
    pub payment_date: Option<String>,

    /// When the transaction finished.
    #[serde(default)]
    pub finish_date: Option<String>,

    /// How the customer paid, such as `CARD`.
    #[serde(default, alias = "paymentMethod")]
    pub method: Option<String>,

    /// The masked number of the card, with its last four digits readable. SimplePay sends it
    /// when the payment registered the card.
    #[serde(default)]
    pub card_mask: Option<String>,

    /// When the registered card expires. SimplePay sends it when the payment registered the
    /// card.
    #[serde(default)]
    pub expiry: Option<String>,

    /// The merchant account the transaction belongs to.
    #[serde(default)]
    pub merchant: Option<String>,
}
