use rust_decimal::Decimal;
use serde::Serialize;

/// The terms of a recurring card registration. A payment started with them returns the recurring
/// tokens in [`PaymentResponse::tokens`](crate::PaymentResponse::tokens).
///
/// ```
/// use netipar_simplepay::Recurring;
///
/// let recurring = Recurring::new(3, "2027-12-31T00:00:00+02:00", 10_000);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recurring {
    times: u32,
    until: String,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    max_amount: Decimal,
}

impl Recurring {
    /// Terms that register `times` tokens, usable until the ISO 8601 moment `until`, each for a
    /// charge of at most `max_amount`.
    #[must_use]
    pub fn new(times: u32, until: impl Into<String>, max_amount: impl Into<Decimal>) -> Self {
        Self {
            times,
            until: until.into(),
            max_amount: max_amount.into(),
        }
    }
}
