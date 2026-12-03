use std::sync::Arc;

use crate::client::Client;
use crate::{PaymentService, SimplePayConfig};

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

    pub(crate) fn client(&self) -> &Client {
        &self.inner.client
    }
}
