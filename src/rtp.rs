use serde_json::{Map, Value};

use crate::wire::{default_deadline, object, random_hex};
use crate::{
    Currency, Error, PaymentResponse, RtpDoRequest, RtpQuery, RtpRef, RtpRefundRequest,
    RtpStartRequest, SimplePay,
};

/// Request to Pay, reached through [`SimplePay::rtp`].
#[derive(Debug, Clone)]
pub struct RtpService<'a> {
    simplepay: &'a SimplePay,
}

impl<'a> RtpService<'a> {
    pub(crate) fn new(simplepay: &'a SimplePay) -> Self {
        Self { simplepay }
    }

    /// Starts a payment request. Send the customer to the response's `payment_url`.
    ///
    /// The customer has to pay by the request's deadline, or within its timeout, or within
    /// [`RtpStartRequest::DEFAULT_DEADLINE`] when it sets neither.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn start(&self, request: &RtpStartRequest) -> Result<PaymentResponse, Error> {
        let mut body = object(request)?;
        default_deadline(
            &mut body,
            "deadline",
            request.timeout.unwrap_or(RtpStartRequest::DEFAULT_DEADLINE),
        );

        let response = self
            .simplepay
            .post("/rtp/start", body, request.currency)
            .await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Sends a batch of payment requests (SimplePay's `do` call). Returns SimplePay's response as
    /// it is.
    ///
    /// A batch without a package reference gets a generated one, and a payment without a deadline
    /// is due within [`RtpDoRequest::DEFAULT_DEADLINE`].
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn do_payments(&self, request: &RtpDoRequest) -> Result<Value, Error> {
        let mut body = object(request)?;

        body.entry("packageRef")
            .or_insert_with(|| format!("pkg{}", &random_hex()[..20]).into());

        let transactions = body.get_mut("transactions").and_then(Value::as_array_mut);

        for transaction in transactions.into_iter().flatten() {
            if let Some(transaction) = transaction.as_object_mut() {
                transaction.insert("currency".to_owned(), request.currency.as_str().into());
                default_deadline(transaction, "deadline", RtpDoRequest::DEFAULT_DEADLINE);
            }
        }

        self.simplepay.post("/rtp/do", body, request.currency).await
    }

    /// Reads payment requests: one by its identifier or order reference, a whole batch, or a
    /// customer's. Returns SimplePay's response as it is.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn query(&self, currency: Currency, query: &RtpQuery) -> Result<Value, Error> {
        self.simplepay
            .post("/rtp/query", object(query)?, currency)
            .await
    }

    /// Refunds all or part of a paid request. Returns SimplePay's response as it is.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn refund(&self, request: &RtpRefundRequest) -> Result<Value, Error> {
        self.simplepay
            .post("/rtp/refund", object(request)?, request.currency)
            .await
    }

    /// Reverses a payment request the customer hasn't paid yet. Returns SimplePay's response as
    /// it is.
    ///
    /// SimplePay reverses one request at a time: for a batch, read its requests with
    /// [`RtpQuery::package`](crate::RtpQuery::package) and reverse each.
    ///
    /// If the customer pays after the reversal, SimplePay transfers the amount back.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn reverse(&self, currency: Currency, payment: RtpRef) -> Result<Value, Error> {
        let mut body = Map::new();
        body.insert("currency".to_owned(), currency.as_str().into());

        match payment {
            RtpRef::Transaction(id) => body.insert("transactionId".to_owned(), id.into()),
            RtpRef::OrderRef(order_ref) => body.insert("orderRef".to_owned(), order_ref.into()),
        };

        self.simplepay.post("/rtp/reverse", body, currency).await
    }
}
