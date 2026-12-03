use serde::Serialize;

/// A URL for each outcome of a payment, where SimplePay sends the customer back. When a request
/// carries them, SimplePay ignores its single `url`.
///
/// ```
/// use netipar_simplepay::RedirectUrls;
///
/// let urls = RedirectUrls::new(
///     "https://example.com/payment/success",
///     "https://example.com/payment/fail",
///     "https://example.com/payment/cancel",
///     "https://example.com/payment/timeout",
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RedirectUrls {
    success: String,
    fail: String,
    cancel: String,
    timeout: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending: Option<String>,
}

impl RedirectUrls {
    /// The URLs of a successful, a failed, a cancelled and a timed-out payment.
    #[must_use]
    pub fn new(
        success: impl Into<String>,
        fail: impl Into<String>,
        cancel: impl Into<String>,
        timeout: impl Into<String>,
    ) -> Self {
        Self {
            success: success.into(),
            fail: fail.into(),
            cancel: cancel.into(),
            timeout: timeout.into(),
            pending: None,
        }
    }

    setters! {
        /// Request to Pay only: where the customer arrives after giving a bank account, before the
        /// transfer arrives.
        pending: String,
    }
}
