use serde_json::Value;

use crate::wire::object;
use crate::{AutoPaymentRequest, Error, SimplePay};

/// Payments with card data your own page collected, reached through
/// [`SimplePay::auto_payment`].
#[derive(Debug, Clone)]
pub struct AutoPaymentService<'a> {
    simplepay: &'a SimplePay,
}

impl<'a> AutoPaymentService<'a> {
    pub(crate) fn new(simplepay: &'a SimplePay) -> Self {
        Self { simplepay }
    }

    /// Charges the card of the request. Returns SimplePay's response as it is.
    ///
    /// The call goes to SimplePay's endpoint for card data, which has a base URL of its own
    /// ([`securepay_url`](crate::SimplePayConfig::securepay_url)). When the card issuer asks for a
    /// 3DS challenge, the call fails with [`Error::Api`] that has
    /// [`ErrorCode::THREE_DS_CHALLENGE_REDIRECT`](crate::ErrorCode::THREE_DS_CHALLENGE_REDIRECT);
    /// send the customer to the `redirectUrl` of its body.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn auto(&self, request: &AutoPaymentRequest) -> Result<Value, Error> {
        self.simplepay
            .post_securepay("/pay/pay/auto/pspHU", object(request)?, request.currency)
            .await
    }
}
