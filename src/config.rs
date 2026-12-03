use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use laravel::config::Env;

use crate::{Currency, Error};

/// The package's settings.
///
/// The service provider reads them from the `SIMPLEPAY_*` environment variables with
/// [`from_env`](Self::from_env). An application changes single fields in its `with_config`
/// callback, which runs after the provider has read the environment.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SimplePayConfig {
    /// Whether API calls go to the SimplePay sandbox instead of the live system.
    pub sandbox: bool,

    /// The merchant accounts. SimplePay issues one per currency.
    pub merchants: BTreeMap<Currency, Merchant>,

    /// The base URLs of SimplePay's API.
    pub api: ApiUrls,

    /// How long a started payment stays open before it times out, unless the request sets its
    /// own.
    pub timeout: Duration,

    /// The settings of merchant-side Google Pay.
    pub google_pay: GooglePayConfig,
}

impl SimplePayConfig {
    /// Reads the settings from the environment.
    ///
    /// | Variable | Setting |
    /// | --- | --- |
    /// | `SIMPLEPAY_SANDBOX` | [`sandbox`](Self::sandbox), `true` unless set |
    /// | `SIMPLEPAY_HUF_MERCHANT`, `SIMPLEPAY_HUF_SECRET_KEY` | The forint merchant account |
    /// | `SIMPLEPAY_EUR_MERCHANT`, `SIMPLEPAY_EUR_SECRET_KEY` | The euro merchant account |
    /// | `SIMPLEPAY_USD_MERCHANT`, `SIMPLEPAY_USD_SECRET_KEY` | The dollar merchant account |
    /// | `SIMPLEPAY_TIMEOUT` | [`timeout`](Self::timeout) in seconds, `600` unless set |
    /// | `SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID` | [`google_pay.merchant_id`](GooglePayConfig::merchant_id) |
    /// | `SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME` | [`google_pay.merchant_name`](GooglePayConfig::merchant_name) |
    ///
    /// A currency gets a merchant account only when both of its variables are set. An invalid
    /// value, such as `SIMPLEPAY_TIMEOUT=soon`, is recorded in `env`, and the application refuses
    /// to start.
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();

        let merchants = Currency::ALL
            .iter()
            .filter_map(|&currency| {
                let id = env.get::<String>(&format!("SIMPLEPAY_{currency}_MERCHANT"))?;
                let secret_key = env.get::<String>(&format!("SIMPLEPAY_{currency}_SECRET_KEY"))?;

                Some((currency, Merchant::new(id, secret_key)))
            })
            .collect();

        Self {
            sandbox: env.get("SIMPLEPAY_SANDBOX").unwrap_or(defaults.sandbox),
            merchants,
            api: defaults.api,
            timeout: env
                .get("SIMPLEPAY_TIMEOUT")
                .map_or(defaults.timeout, Duration::from_secs),
            google_pay: GooglePayConfig {
                merchant_id: env.get("SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID"),
                merchant_name: env.get("SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME"),
            },
        }
    }

    /// The merchant account of a currency.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MerchantNotConfigured`] when the currency has no merchant account.
    pub fn merchant(&self, currency: Currency) -> Result<&Merchant, Error> {
        self.merchants
            .get(&currency)
            .ok_or(Error::MerchantNotConfigured(currency))
    }

    /// The merchant account with the given identifier. SimplePay names the merchant, not the
    /// currency, in some of the messages it sends.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownMerchant`] when no configured account has the identifier.
    pub fn merchant_by_id(&self, id: &str) -> Result<&Merchant, Error> {
        self.merchants
            .values()
            .find(|merchant| merchant.id == id)
            .ok_or_else(|| Error::UnknownMerchant(id.to_owned()))
    }

    /// The base URL of the payment API: the sandbox's or the live system's, as
    /// [`sandbox`](Self::sandbox) says.
    #[must_use]
    pub fn api_url(&self) -> &str {
        if self.sandbox {
            &self.api.sandbox
        } else {
            &self.api.live
        }
    }

    /// The base URL of the endpoints that take card data, chosen as [`api_url`](Self::api_url)
    /// is.
    #[must_use]
    pub fn securepay_url(&self) -> &str {
        if self.sandbox {
            &self.api.sandbox_securepay
        } else {
            &self.api.live_securepay
        }
    }
}

/// The settings of an application that set no `SIMPLEPAY_*` variable: the sandbox, no merchant
/// account, SimplePay's official URLs, and a ten-minute payment timeout.
impl Default for SimplePayConfig {
    fn default() -> Self {
        Self {
            sandbox: true,
            merchants: BTreeMap::new(),
            api: ApiUrls::default(),
            timeout: Duration::from_secs(600),
            google_pay: GooglePayConfig::default(),
        }
    }
}

/// A merchant account: the identifier SimplePay issued and the secret key that signs its
/// messages.
#[derive(Clone, PartialEq, Eq)]
pub struct Merchant {
    /// The merchant's identifier, sent as `merchant` in API bodies.
    pub id: String,

    /// The secret key that signs requests and verifies SimplePay's messages.
    pub secret_key: String,
}

impl Merchant {
    /// A merchant account with the given identifier and secret key.
    #[must_use]
    pub fn new(id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            secret_key: secret_key.into(),
        }
    }
}

/// Hides the secret key, so logging a configuration never leaks it.
impl fmt::Debug for Merchant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Merchant")
            .field("id", &self.id)
            .field("secret_key", &"[redacted]")
            .finish()
    }
}

/// The base URLs of SimplePay's API. The defaults are SimplePay's official URLs; change them
/// only to point the package at a stand-in server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiUrls {
    /// The payment API of the live system.
    pub live: String,

    /// The payment API of the sandbox.
    pub sandbox: String,

    /// The live system's endpoints that take card data.
    pub live_securepay: String,

    /// The sandbox's endpoints that take card data.
    pub sandbox_securepay: String,
}

impl Default for ApiUrls {
    fn default() -> Self {
        Self {
            live: "https://secure.simplepay.hu/payment".to_owned(),
            sandbox: "https://sandbox.simplepay.hu/payment".to_owned(),
            live_securepay: "https://securepay.simplepay.hu".to_owned(),
            sandbox_securepay: "https://sandbox.simplepay.hu".to_owned(),
        }
    }
}

/// The settings of merchant-side Google Pay, from the Google Pay & Wallet Console. The checkout
/// page needs them to show the Google Pay button.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GooglePayConfig {
    /// The merchant's identifier at Google.
    pub merchant_id: Option<String>,

    /// The merchant's name, as the Google Pay sheet shows it.
    pub merchant_name: Option<String>,
}
