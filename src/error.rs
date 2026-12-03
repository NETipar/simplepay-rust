use std::fmt;

use serde_json::Value;

use crate::{Currency, ErrorCode};

/// What can go wrong when the package talks to SimplePay.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No merchant account is configured for the currency.
    #[error("SimplePay merchant not configured for currency: {0}")]
    MerchantNotConfigured(Currency),

    /// No configured merchant account has this identifier.
    #[error("SimplePay merchant not configured: {0}")]
    UnknownMerchant(String),

    /// The request got no answer: SimplePay couldn't be reached, or it didn't answer in time.
    #[error("SimplePay request failed: {0}")]
    Transport(#[source] laravel::http::client::Error),

    /// SimplePay answered with an HTTP error status.
    #[error("SimplePay API error: HTTP {status} - {body}")]
    Http {
        /// The HTTP status code.
        status: u16,
        /// The response body, as text.
        body: String,
    },

    /// A message from SimplePay has no signature, or the signature doesn't match the message.
    #[error("SimplePay response signature verification failed")]
    InvalidSignature,

    /// A request couldn't be written as JSON, or a response isn't the JSON the package expects.
    #[error("invalid SimplePay JSON: {0}")]
    Json(#[from] serde_json::Error),

    /// A message from SimplePay isn't what it should be, such as a back URL parameter that isn't
    /// Base64.
    #[error("{0}")]
    Malformed(&'static str),

    /// A query found no transaction.
    #[error("No transactions found in query response")]
    TransactionNotFound,

    /// SimplePay answered with error codes.
    #[error(transparent)]
    Api(#[from] ApiError),
}

/// A SimplePay response that carries error codes.
///
/// The message lists every code with its description, such as
/// `[5083] Token times szükséges; [5044] Recurring nincs engedélyezve`.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    codes: Vec<ErrorCode>,
    body: Value,
}

impl ApiError {
    /// An error with the response's codes and its whole body.
    #[must_use]
    pub fn new(codes: impl IntoIterator<Item = impl Into<ErrorCode>>, body: Value) -> Self {
        Self {
            codes: codes.into_iter().map(Into::into).collect(),
            body,
        }
    }

    /// The codes, in the order SimplePay sent them.
    #[must_use]
    pub fn codes(&self) -> &[ErrorCode] {
        &self.codes
    }

    /// Whether the response carries the code.
    #[must_use]
    pub fn has(&self, code: impl Into<ErrorCode>) -> bool {
        self.codes.contains(&code.into())
    }

    /// The whole response body. A response with error codes can still hold data you need, such
    /// as the `redirectUrl` of a 3DS challenge ([`ErrorCode::THREE_DS_CHALLENGE_REDIRECT`]).
    #[must_use]
    pub fn body(&self) -> &Value {
        &self.body
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, code) in self.codes.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }

            write!(f, "{code}")?;
        }

        Ok(())
    }
}

impl std::error::Error for ApiError {}
