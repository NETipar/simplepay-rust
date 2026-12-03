use std::time::Duration;

use rust_decimal::Decimal;
use serde::Serialize;

use crate::{Currency, Item};

/// An instant payment (EAM, known as qvik) to start with
/// [`PaymentService::start_eam`](crate::PaymentService::start_eam).
///
/// ```
/// use netipar_simplepay::{Currency, EamStartRequest};
///
/// // A QR code and a deeplink.
/// let request = EamStartRequest::new(
///     Currency::Huf,
///     3000,
///     "ORDER-EAM-001",
///     "customer@example.com",
///     "https://example.com/simplepay/back",
/// )
/// .eam_type(4);
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EamStartRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    url: String,
    language: String,
    eam_type: u8,
    // The service turns it into the moment the payment times out.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Vec<Item>>,
}

impl EamStartRequest {
    /// An instant payment of `total`, started with a QR code and a Hungarian payment page.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            url: url.into(),
            language: "HU".to_owned(),
            eam_type: 1,
            timeout: None,
            items: None,
        }
    }

    /// The lines of the order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = Some(items.into_iter().collect());
        self
    }

    /// How the customer starts the payment: `1` QR code, `2` deeplink, `3` NFC, `4` QR code and
    /// deeplink, `5` QR code and NFC, `6` deeplink and NFC, `7` all three.
    #[must_use]
    pub fn eam_type(mut self, eam_type: u8) -> Self {
        self.eam_type = eam_type;
        self
    }

    default_setters! {
        /// The two-letter code of the payment page's language.
        language: String,
    }

    setters! {
        /// How long the payment stays open, instead of the configured timeout.
        timeout: Duration,
    }
}
