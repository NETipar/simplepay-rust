//! The settings read from the environment, and the merchant accounts they hold.

use std::time::Duration;

use laravel::config::Env;
use netipar_simplepay::{Currency, Error, Merchant, SimplePayConfig};

fn env<const N: usize>(vars: [(&str, &str); N]) -> Env {
    vars.into_iter().collect()
}

fn merchants() -> Env {
    env([
        ("SIMPLEPAY_HUF_MERCHANT", "TEST_HUF_MERCHANT"),
        ("SIMPLEPAY_HUF_SECRET_KEY", "TEST_HUF_SECRET_KEY"),
        ("SIMPLEPAY_EUR_MERCHANT", "TEST_EUR_MERCHANT"),
        ("SIMPLEPAY_EUR_SECRET_KEY", "TEST_EUR_SECRET_KEY"),
        ("SIMPLEPAY_USD_MERCHANT", "TEST_USD_MERCHANT"),
        ("SIMPLEPAY_USD_SECRET_KEY", "TEST_USD_SECRET_KEY"),
    ])
}

#[test]
fn an_empty_environment_gives_the_defaults() {
    let env = Env::default();
    let config = SimplePayConfig::from_env(&env);

    assert!(config.sandbox);
    assert!(config.merchants.is_empty());
    assert_eq!(config.timeout, Duration::from_secs(600));
    assert_eq!(config.google_pay.merchant_id, None);
    assert_eq!(config.google_pay.merchant_name, None);
    assert_eq!(config.api, SimplePayConfig::default().api);
    assert!(env.validate().is_ok());
}

#[test]
fn every_currency_reads_its_merchant_account() {
    let config = SimplePayConfig::from_env(&merchants());

    assert_eq!(
        config.merchant(Currency::Huf).unwrap(),
        &Merchant::new("TEST_HUF_MERCHANT", "TEST_HUF_SECRET_KEY")
    );
    assert_eq!(
        config.merchant(Currency::Eur).unwrap().id,
        "TEST_EUR_MERCHANT"
    );
    assert_eq!(
        config.merchant(Currency::Usd).unwrap().secret_key,
        "TEST_USD_SECRET_KEY"
    );
}

#[test]
fn a_currency_needs_both_variables_for_a_merchant_account() {
    let config = SimplePayConfig::from_env(&env([
        ("SIMPLEPAY_HUF_MERCHANT", "TEST_HUF_MERCHANT"),
        ("SIMPLEPAY_EUR_MERCHANT", "TEST_EUR_MERCHANT"),
        ("SIMPLEPAY_EUR_SECRET_KEY", ""),
        ("SIMPLEPAY_USD_SECRET_KEY", "TEST_USD_SECRET_KEY"),
    ]));

    assert!(config.merchants.is_empty());
}

#[test]
fn a_currency_without_a_merchant_account_is_an_error() {
    let config = SimplePayConfig::default();

    let error = config.merchant(Currency::Huf).unwrap_err();

    assert!(matches!(error, Error::MerchantNotConfigured(Currency::Huf)));
    assert_eq!(
        error.to_string(),
        "SimplePay merchant not configured for currency: HUF"
    );
}

#[test]
fn a_merchant_account_is_found_by_its_identifier() {
    let config = SimplePayConfig::from_env(&merchants());

    assert_eq!(
        config
            .merchant_by_id("TEST_EUR_MERCHANT")
            .unwrap()
            .secret_key,
        "TEST_EUR_SECRET_KEY"
    );

    let error = config.merchant_by_id("SOMEONE_ELSE").unwrap_err();

    assert!(matches!(&error, Error::UnknownMerchant(id) if id == "SOMEONE_ELSE"));
    assert_eq!(
        error.to_string(),
        "SimplePay merchant not configured: SOMEONE_ELSE"
    );
}

#[test]
fn the_environment_sets_the_mode_the_timeout_and_google_pay() {
    let config = SimplePayConfig::from_env(&env([
        ("SIMPLEPAY_SANDBOX", "false"),
        ("SIMPLEPAY_TIMEOUT", "90"),
        ("SIMPLEPAY_GOOGLE_PAY_MERCHANT_ID", "BCR2DN4T"),
        ("SIMPLEPAY_GOOGLE_PAY_MERCHANT_NAME", "Example Shop"),
    ]));

    assert!(!config.sandbox);
    assert_eq!(config.timeout, Duration::from_secs(90));
    assert_eq!(config.google_pay.merchant_id.as_deref(), Some("BCR2DN4T"));
    assert_eq!(
        config.google_pay.merchant_name.as_deref(),
        Some("Example Shop")
    );
}

#[test]
fn the_mode_selects_the_api_urls() {
    let mut config = SimplePayConfig::default();

    assert_eq!(config.api_url(), "https://sandbox.simplepay.hu/payment");
    assert_eq!(config.securepay_url(), "https://sandbox.simplepay.hu");

    config.sandbox = false;

    assert_eq!(config.api_url(), "https://secure.simplepay.hu/payment");
    assert_eq!(config.securepay_url(), "https://securepay.simplepay.hu");
}

#[test]
fn an_invalid_value_is_reported_by_the_environment() {
    let env = env([("SIMPLEPAY_TIMEOUT", "soon")]);

    let config = SimplePayConfig::from_env(&env);

    assert_eq!(config.timeout, Duration::from_secs(600));
    assert!(
        env.validate()
            .unwrap_err()
            .to_string()
            .contains("SIMPLEPAY_TIMEOUT")
    );
}

#[test]
fn debug_output_hides_the_secret_keys() {
    let config = SimplePayConfig::from_env(&merchants());

    let debug = format!("{config:?}");

    assert!(debug.contains("TEST_HUF_MERCHANT"), "{debug}");
    assert!(debug.contains("[redacted]"), "{debug}");
    assert!(!debug.contains("TEST_HUF_SECRET_KEY"), "{debug}");
}
