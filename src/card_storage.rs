use serde_json::{Map, Value};

use crate::wire::object;
use crate::{CardStorageDoRequest, Currency, Error, RecurringRequest, SimplePay};

/// Stored cards, reached through [`SimplePay::card_storage`].
///
/// Every call returns SimplePay's response as it is. When the card issuer asks for a 3DS
/// challenge, a payment fails with [`Error::Api`] that has
/// [`ErrorCode::THREE_DS_CHALLENGE_REDIRECT`](crate::ErrorCode::THREE_DS_CHALLENGE_REDIRECT); send
/// the customer to the `redirectUrl` of its body.
#[derive(Debug, Clone)]
pub struct CardStorageService<'a> {
    simplepay: &'a SimplePay,
}

impl<'a> CardStorageService<'a> {
    pub(crate) fn new(simplepay: &'a SimplePay) -> Self {
        Self { simplepay }
    }

    /// Charges a stored card: a OneClick payment (SimplePay's `do` call).
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn do_payment(&self, request: &CardStorageDoRequest) -> Result<Value, Error> {
        self.simplepay
            .post("/v2/do", object(request)?, request.currency)
            .await
    }

    /// Charges a recurring token of a card registration (SimplePay's `dorecurring` call).
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn do_recurring(&self, request: &RecurringRequest) -> Result<Value, Error> {
        self.simplepay
            .post("/v2/dorecurring", object(request)?, request.currency)
            .await
    }

    /// Reads a stored card, with the payments made with it when `history` is set.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn card_query(
        &self,
        currency: Currency,
        card_id: &str,
        history: bool,
    ) -> Result<Value, Error> {
        let mut body = named(currency, "cardId", card_id);
        body.insert("history".to_owned(), history.into());

        self.simplepay.post("/v2/cardquery", body, currency).await
    }

    /// Deletes a stored card.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn card_cancel(&self, currency: Currency, card_id: &str) -> Result<Value, Error> {
        self.simplepay
            .post(
                "/v2/cardcancel",
                named(currency, "cardId", card_id),
                currency,
            )
            .await
    }

    /// Reads a recurring token.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn token_query(&self, currency: Currency, token: &str) -> Result<Value, Error> {
        self.simplepay
            .post("/v2/tokenquery", named(currency, "token", token), currency)
            .await
    }

    /// Deletes a recurring token.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn token_cancel(&self, currency: Currency, token: &str) -> Result<Value, Error> {
        self.simplepay
            .post("/v2/tokencancel", named(currency, "token", token), currency)
            .await
    }
}

/// The body of a call that names one card or token of a currency's merchant account.
fn named(currency: Currency, key: &str, value: &str) -> Map<String, Value> {
    let mut body = Map::new();
    body.insert("currency".to_owned(), currency.as_str().into());
    body.insert(key.to_owned(), value.into());

    body
}
