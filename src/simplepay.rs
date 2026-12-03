use std::sync::Arc;

use serde_json::{Map, Value};

use crate::client::Client;
use crate::{
    AutoPaymentService, CardStorageService, Currency, Error, PaymentService, RtpService,
    SimplePayConfig,
};

/// The SimplePay client, which handlers receive as `Inject<SimplePay>`.
///
/// Cloning it is cheap: the clones share one HTTP client and one configuration.
#[derive(Debug, Clone)]
pub struct SimplePay {
    inner: Arc<Inner>,
}

#[derive(Debug)]
struct Inner {
    config: SimplePayConfig,
    client: Client,
}

impl SimplePay {
    /// Builds a client from the package's settings.
    #[must_use]
    pub fn new(config: &SimplePayConfig) -> Self {
        Self {
            inner: Arc::new(Inner {
                config: config.clone(),
                client: Client::new(),
            }),
        }
    }

    /// The settings the client was built from.
    #[must_use]
    pub fn config(&self) -> &SimplePayConfig {
        &self.inner.config
    }

    /// Whether the client talks to the SimplePay sandbox instead of the live system.
    #[must_use]
    pub fn is_sandbox(&self) -> bool {
        self.inner.config.sandbox
    }

    /// Payments: starting one, finishing or refunding it, and reading its state.
    #[must_use]
    pub fn payment(&self) -> PaymentService<'_> {
        PaymentService::new(self)
    }

    /// Stored cards: OneClick and recurring payments, and the cards and tokens behind them.
    #[must_use]
    pub fn card_storage(&self) -> CardStorageService<'_> {
        CardStorageService::new(self)
    }

    /// Payments with card data your own page collected.
    #[must_use]
    pub fn auto_payment(&self) -> AutoPaymentService<'_> {
        AutoPaymentService::new(self)
    }

    /// Request to Pay: payment requests the customer approves in their banking app.
    #[must_use]
    pub fn rtp(&self) -> RtpService<'_> {
        RtpService::new(self)
    }

    /// Posts a body to an endpoint of the payment API, for the merchant account of the currency.
    pub(crate) async fn post(
        &self,
        endpoint: &str,
        body: Map<String, Value>,
        currency: Currency,
    ) -> Result<Value, Error> {
        let merchant = self.config().merchant(currency)?;
        let url = format!("{}{endpoint}", self.config().api_url());

        self.inner.client.post(&url, body, merchant).await
    }

    /// Posts a body to an endpoint that takes card data.
    pub(crate) async fn post_securepay(
        &self,
        endpoint: &str,
        body: Map<String, Value>,
        currency: Currency,
    ) -> Result<Value, Error> {
        let merchant = self.config().merchant(currency)?;
        let url = format!("{}{endpoint}", self.config().securepay_url());

        self.inner.client.post(&url, body, merchant).await
    }
}
