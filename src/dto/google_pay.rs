use std::time::Duration;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::lenient;
use super::secret::Secret;
use crate::{Address, Currency, TransactionType};

/// Charges a Google Pay token on your own checkout page, with
/// [`PaymentService::do_google_pay`](crate::PaymentService::do_google_pay).
///
/// ```
/// use netipar_simplepay::{Currency, GooglePayDoRequest};
///
/// let request = GooglePayDoRequest::new(
///     Currency::Huf,
///     1500,
///     "ORDER-GPAY-001",
///     "customer@example.com",
///     "base64-token-from-google-pay",
///     "https://example.com/simplepay/back",
/// )
/// .three_ds_req_auth_method("02");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GooglePayDoRequest {
    pub(crate) currency: Currency,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    total: Decimal,
    order_ref: String,
    customer_email: String,
    google_pay_token: Secret,
    url: String,
    language: String,
    #[serde(rename = "type")]
    transaction_type: TransactionType,
    #[serde(
        rename = "threeDSReqAuthMethod",
        skip_serializing_if = "Option::is_none"
    )]
    three_ds_req_auth_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invoice: Option<Address>,
    #[serde(skip_serializing_if = "Option::is_none")]
    customer: Option<String>,
    // The service turns it into the moment the payment times out.
    #[serde(skip)]
    pub(crate) timeout: Option<Duration>,
}

impl GooglePayDoRequest {
    /// A customer-initiated payment of `total`. `google_pay_token` is the Base64 encoded
    /// `paymentMethodData.tokenizationData.token` from Google Pay, and `url` is where SimplePay
    /// sends the customer back after a 3DS challenge.
    #[must_use]
    pub fn new(
        currency: Currency,
        total: impl Into<Decimal>,
        order_ref: impl Into<String>,
        customer_email: impl Into<String>,
        google_pay_token: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            currency,
            total: total.into(),
            order_ref: order_ref.into(),
            customer_email: customer_email.into(),
            google_pay_token: Secret::new(google_pay_token),
            url: url.into(),
            language: "HU".to_owned(),
            transaction_type: TransactionType::Cit,
            three_ds_req_auth_method: None,
            invoice: None,
            customer: None,
            timeout: None,
        }
    }

    default_setters! {
        /// The two-letter code of the customer's language.
        language: String,
        /// Who starts the transaction, sent as `type`.
        transaction_type: TransactionType,
    }

    setters! {
        /// How the customer is registered with you, sent as `threeDSReqAuthMethod`: `01` for a
        /// guest, `02` for a customer registered with you, `05` for a third-party login.
        three_ds_req_auth_method: String,
        /// The billing address.
        invoice: Address,
        /// The customer's name.
        customer: String,
        /// How long the payment stays open, instead of the configured timeout.
        timeout: Duration,
    }
}

/// What SimplePay answers to a Google Pay charge.
///
/// When the card issuer asks for a 3DS challenge, the response carries the
/// [`redirect_url`](Self::redirect_url) to send the customer to. That is a normal outcome, not an
/// error.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GooglePayResponse {
    /// The identifier SimplePay gave the transaction.
    #[serde(deserialize_with = "lenient::u64")]
    pub transaction_id: u64,

    /// Your own reference of the order.
    pub order_ref: String,

    /// The currency of the payment.
    #[serde(default)]
    pub currency: Option<Currency>,

    /// The amount of the payment.
    #[serde(default)]
    pub total: Option<Decimal>,

    /// Where the customer completes the 3DS challenge, when the issuer asks for one.
    #[serde(default)]
    pub redirect_url: Option<String>,
}

impl GooglePayResponse {
    /// Whether the card issuer asked for a 3DS challenge: send the customer to
    /// [`redirect_url`](Self::redirect_url).
    #[must_use]
    pub fn requires_challenge(&self) -> bool {
        self.redirect_url.is_some()
    }
}

/// The values the Google Pay button needs on your checkout page, from
/// [`PaymentService::google_pay_config`](crate::PaymentService::google_pay_config). It serializes
/// to the names SimplePay's Google Pay guide uses, ready to hand to the page as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GooglePayButtonConfig {
    /// Your merchant identifier at Google.
    pub gpay_merchant_id: Option<String>,

    /// Your name, as the Google Pay sheet shows it.
    pub gpay_merchant_name: Option<String>,

    /// The Google Pay environment: `TEST` in the sandbox, `PRODUCTION` otherwise.
    pub gpay_environment: &'static str,

    /// The payment gateway, which is always `simplepay`.
    pub gateway: &'static str,

    /// The SimplePay merchant account of the currency.
    pub gateway_merchant_id: String,

    /// The payment method type, which is always `CARD`.
    pub payment_type: &'static str,

    /// The amount as text, with at most two decimals and no trailing zeros.
    pub total: String,

    /// The currency of the payment.
    pub currency: Currency,
}
