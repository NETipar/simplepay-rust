use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value};

use crate::wire::{default_deadline, object};
use crate::{
    ApiError, ApplePayDoRequest, ApplePayStartRequest, BackResponse, Currency, Decimal,
    EamStartRequest, Error, ErrorCode, FinishRequest, FinishResponse, GooglePayButtonConfig,
    GooglePayDoRequest, GooglePayResponse, IpnMessage, Merchant, PaymentRequest, PaymentResponse,
    QueryResponse, RefundRequest, RefundResponse, SimplePay, StatusResponse, TransactionRef,
    signature,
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
        let mut body = object(request)?;
        self.timeout(&mut body, request.timeout);

        let response = self
            .simplepay
            .post("/v2/start", body, request.currency)
            .await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Starts an instant payment (EAM, known as qvik). Returns SimplePay's response as it is.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn start_eam(&self, request: &EamStartRequest) -> Result<Value, Error> {
        let mut body = object(request)?;
        self.timeout(&mut body, request.timeout);

        self.simplepay
            .post("/v2/starteam", body, request.currency)
            .await
    }

    /// Starts an Apple Pay session. Returns SimplePay's response as it is; the page hands it to
    /// Apple Pay.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn start_apple_pay(&self, request: &ApplePayStartRequest) -> Result<Value, Error> {
        let mut body = object(request)?;
        self.timeout(&mut body, request.timeout);

        self.simplepay
            .post("/v2/startapplepay", body, request.currency)
            .await
    }

    /// Completes an Apple Pay payment with the token Apple Pay gave the page. Returns SimplePay's
    /// response as it is.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn do_apple_pay(&self, request: &ApplePayDoRequest) -> Result<Value, Error> {
        self.simplepay
            .post("/v2/doapplepay", object(request)?, request.currency)
            .await
    }

    /// Charges a Google Pay token on your own checkout page.
    ///
    /// When the card issuer asks for a 3DS challenge, SimplePay answers with error code 3004 and a
    /// redirect URL. That is a normal outcome here: the response carries the URL in
    /// [`redirect_url`](GooglePayResponse::redirect_url) instead of the call failing.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with other error codes.
    pub async fn do_google_pay(
        &self,
        request: &GooglePayDoRequest,
    ) -> Result<GooglePayResponse, Error> {
        let mut body = object(request)?;
        self.timeout(&mut body, request.timeout);

        let response = match self
            .simplepay
            .post("/v2/dogooglepay", body, request.currency)
            .await
        {
            Ok(response) => response,
            Err(Error::Api(error)) if is_challenge(&error) => error.body().clone(),
            Err(error) => return Err(error),
        };

        Ok(serde_json::from_value(response)?)
    }

    /// The values the Google Pay button needs on your checkout page.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MerchantNotConfigured`] when the currency has no merchant account.
    pub fn google_pay_config(
        &self,
        currency: Currency,
        total: impl Into<Decimal>,
    ) -> Result<GooglePayButtonConfig, Error> {
        let config = self.simplepay.config();

        Ok(GooglePayButtonConfig {
            gpay_merchant_id: config.google_pay.merchant_id.clone(),
            gpay_merchant_name: config.google_pay.merchant_name.clone(),
            gpay_environment: if config.sandbox { "TEST" } else { "PRODUCTION" },
            gateway: "simplepay",
            gateway_merchant_id: config.merchant(currency)?.id.clone(),
            payment_type: "CARD",
            total: total.into().round_dp(2).normalize().to_string(),
            currency,
        })
    }

    /// Finishes a two-step payment: charges all or part of the amount it reserved. An amount of
    /// zero releases the whole reservation.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the currency has no merchant account, the request fails, or
    /// SimplePay answers with error codes.
    pub async fn finish(&self, request: &FinishRequest) -> Result<FinishResponse, Error> {
        let response = self
            .simplepay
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
            .simplepay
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
        let merchant = self.simplepay.config().merchant(currency)?;

        let mut body = Map::new();
        body.insert("currency".to_owned(), currency.as_str().into());

        match transaction.into() {
            TransactionRef::Id(id) => body.insert("transactionIds".to_owned(), vec![id].into()),
            TransactionRef::OrderRef(order_ref) => {
                body.insert("orderRefs".to_owned(), vec![order_ref].into())
            }
        };

        let response = self.simplepay.post("/v2/query", body, currency).await?;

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

        let response = self.simplepay.post("/v2/status", body, currency).await?;

        Ok(serde_json::from_value(response)?)
    }

    /// Cancels a transaction that is still in the `INIT` status: the customer hasn't started to
    /// pay. SimplePay refuses it once the payment is in progress. Returns SimplePay's response as
    /// it is.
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

        self.simplepay
            .post("/v2/transactionCancel", body, currency)
            .await
    }

    /// Reads what SimplePay appended to the back URL: `r`, the Base64 encoded result, and `s`, its
    /// signature.
    ///
    /// The package's back route calls it for you; call it yourself in a back route of your own.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when `r` isn't Base64 or isn't the JSON SimplePay sends, when it names
    /// a merchant that isn't configured, or when `s` isn't its signature.
    pub fn handle_back(&self, r: &str, s: &str) -> Result<BackResponse, Error> {
        let json = STANDARD
            .decode(r)
            .map_err(|_| Error::Malformed("Invalid base64 in back response r parameter"))?;

        let back: BackResponse = serde_json::from_slice(&json)?;

        let merchant = self
            .simplepay
            .config()
            .merchant_by_id(back.merchant.as_deref().unwrap_or_default())?;

        if !signature::verify(&merchant.secret_key, &json, s) {
            return Err(Error::InvalidSignature);
        }

        Ok(back)
    }

    /// Reads an IPN after verifying its signature. `body` is the request body exactly as it
    /// arrived, and `signature` is the value of its `Signature` header.
    ///
    /// The package's IPN route calls it for you; call it yourself in an IPN route of your own.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the body isn't the JSON SimplePay sends, when it names no
    /// configured merchant (or, without a merchant, no configured currency), or when `signature`
    /// isn't its signature.
    pub fn handle_ipn(&self, body: &[u8], signature: &str) -> Result<IpnMessage, Error> {
        self.verified_ipn(body, signature)
            .map(|(message, _)| message)
    }

    /// An IPN with the merchant account it belongs to, whose key signs the acknowledgement.
    pub(crate) fn verified_ipn(
        &self,
        body: &[u8],
        signature: &str,
    ) -> Result<(IpnMessage, &'a Merchant), Error> {
        let config = self.simplepay.config();
        let data: Value = serde_json::from_slice(body)?;

        // The official SDK picks the key by the merchant the IPN names; an IPN names no currency.
        let merchant = if let Some(merchant) = data["merchant"].as_str() {
            config.merchant_by_id(merchant)?
        } else if !data["currency"].is_null() {
            config.merchant(serde_json::from_value(data["currency"].clone())?)?
        } else {
            return Err(Error::Malformed(
                "IPN body must contain currency or merchant",
            ));
        };

        if !signature::verify(&merchant.secret_key, body, signature) {
            return Err(Error::InvalidSignature);
        }

        Ok((serde_json::from_value(data)?, merchant))
    }

    /// Sets the moment the payment times out: after the request's timeout, or after the configured
    /// one when the request sets none.
    fn timeout(&self, body: &mut Map<String, Value>, timeout: Option<std::time::Duration>) {
        default_deadline(
            body,
            "timeout",
            timeout.unwrap_or(self.simplepay.config().timeout),
        );
    }
}

/// Names the transaction of a request by its identifier or its order reference.
fn identify(body: &mut Map<String, Value>, transaction: TransactionRef) {
    match transaction {
        TransactionRef::Id(id) => body.insert("transactionId".to_owned(), id.into()),
        TransactionRef::OrderRef(order_ref) => body.insert("orderRef".to_owned(), order_ref.into()),
    };
}

/// Whether an API error is a 3DS challenge that names the transaction and where to send the
/// customer.
fn is_challenge(error: &ApiError) -> bool {
    let body = error.body();

    error.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT)
        && body["redirectUrl"].is_string()
        && !body["transactionId"].is_null()
        && !body["orderRef"].is_null()
}
