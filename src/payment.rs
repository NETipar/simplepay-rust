use std::time::Duration;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::{
    Currency, Error, FinishRequest, FinishResponse, Merchant, PaymentRequest, PaymentResponse,
    QueryResponse, RefundRequest, RefundResponse, SimplePay, StatusResponse, TransactionRef,
};

/// Payments, reached through [`SimplePay::payment`].
#[derive(Debug, Clone)]
pub struct PaymentService<'a> {
    simplepay: &'a SimplePay,
}

impl<'a> PaymentService<'a> {
    pub(crate) fn new(simplepay: &'a SimplePay) -> Self {
        Self { simplepay }
    }

    /// Starts a payment. Send the customer to the response's `payment_url`.
    ///
    /// The payment times out after the request's timeout, or after the configured
    /// [`timeout`](crate::SimplePayConfig::timeout) when the request sets none.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn start(&self, request: &PaymentRequest) -> Result<PaymentResponse, Error> {
        let config = self.simplepay.config();

        let mut body = object(request)?;
        body.insert(
            "timeout".to_owned(),
            deadline(request.timeout.unwrap_or(config.timeout)).into(),
        );

        let response = self.post("/v2/start", body, request.currency).await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Finishes a two-step payment: charges all or part of the amount it reserved.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn finish(&self, request: &FinishRequest) -> Result<FinishResponse, Error> {
        let response = self
            .post("/v2/finish", object(request)?, request.currency)
            .await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Refunds all or part of a payment.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse, Error> {
        let response = self
            .post("/v2/refund", object(request)?, request.currency)
            .await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Reads a transaction with its details. Name it by its SimplePay identifier or by your order
    /// reference.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails,
    /// SimplePay answers with error codes, or it finds no such transaction.
    pub async fn query(
        &self,
        currency: Currency,
        transaction: impl Into<TransactionRef>,
    ) -> Result<QueryResponse, Error> {
        let merchant = self.merchant(currency)?;

        let mut body = Map::new();
        body.insert("currency".to_owned(), currency.as_str().into());

        match transaction.into() {
            TransactionRef::Id(id) => body.insert("transactionIds".to_owned(), vec![id].into()),
            TransactionRef::OrderRef(order_ref) => {
                body.insert("orderRefs".to_owned(), vec![order_ref].into())
            }
        };

        let response = self.post("/v2/query", body, currency).await?;

        QueryResponse::from_response(response, currency, &merchant.id)
    }

    /// Reads only the current status of a transaction. It is lighter than [`query`](Self::query),
    /// which suits polling.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn status(
        &self,
        currency: Currency,
        transaction: impl Into<TransactionRef>,
    ) -> Result<StatusResponse, Error> {
        let mut body = Map::new();
        identify(&mut body, transaction.into());

        let response = self.post("/v2/status", body, currency).await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Cancels a transaction the customer hasn't paid yet. Returns SimplePay's response as it is.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn cancel(
        &self,
        currency: Currency,
        transaction: impl Into<TransactionRef>,
    ) -> Result<Value, Error> {
        let mut body = Map::new();
        body.insert("currency".to_owned(), currency.as_str().into());
        identify(&mut body, transaction.into());

        self.post("/v2/transactionCancel", body, currency).await
    }

    fn merchant(&self, currency: Currency) -> Result<&'a Merchant, Error> {
        self.simplepay.config().merchant(currency)
    }

    async fn post(
        &self,
        endpoint: &str,
        body: Map<String, Value>,
        currency: Currency,
    ) -> Result<Value, Error> {
        let merchant = self.merchant(currency)?;
        let url = format!("{}{endpoint}", self.simplepay.config().api_url());

        self.simplepay.client().post(&url, body, merchant).await
    }
}

/// A request as the JSON object the client completes and signs.
fn object(request: &impl Serialize) -> Result<Map<String, Value>, Error> {
    Ok(serde_json::from_value(serde_json::to_value(request)?)?)
}

/// Names the transaction of a request by its identifier or its order reference.
fn identify(body: &mut Map<String, Value>, transaction: TransactionRef) {
    match transaction {
        TransactionRef::Id(id) => body.insert("transactionId".to_owned(), id.into()),
        TransactionRef::OrderRef(order_ref) => body.insert("orderRef".to_owned(), order_ref.into()),
    };
}

/// The moment `timeout` from now, as SimplePay reads it: ISO 8601 with a UTC offset.
fn deadline(timeout: Duration) -> String {
    laravel::now()
        .saturating_add(timeout)
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string()
}
