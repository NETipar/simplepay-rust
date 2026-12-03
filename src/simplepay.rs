use crate::SimplePayConfig;

/// The SimplePay client, which handlers receive as `Inject<SimplePay>`.
#[derive(Debug, Clone)]
pub struct SimplePay {
    sandbox: bool,
}

impl SimplePay {
    /// Builds a client from the package's settings.
    #[must_use]
    pub fn new(config: &SimplePayConfig) -> Self {
        Self {
            sandbox: config.sandbox,
        }
    }

    /// Whether the client talks to the SimplePay sandbox instead of the live system.
    #[must_use]
    pub fn is_sandbox(&self) -> bool {
        self.sandbox
    }
}
