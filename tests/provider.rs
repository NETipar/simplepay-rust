//! The service provider, wired into a host application through the native lifecycle.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use netipar_simplepay::{Currency, Merchant, SimplePay, SimplePayConfig, SimplePayServiceProvider};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SimplePayServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/environment", environment);
            });
        })
}

fn create() -> Application {
    configure().create()
}

/// A host route that reads the injected client, as an application's handler would.
async fn environment(simplepay: Inject<SimplePay>) -> &'static str {
    if simplepay.is_sandbox() {
        "sandbox"
    } else {
        "live"
    }
}

#[laravel::test(app = create)]
async fn the_client_uses_the_sandbox_by_default(app: Application) {
    assert!(app.config().section::<SimplePayConfig>().sandbox);

    app.get("/environment")
        .await
        .assert_ok()
        .assert_see("sandbox");
}

#[laravel::test]
async fn the_environment_selects_the_live_system() {
    let app = configure().with_env("SIMPLEPAY_SANDBOX", "false").create();

    app.get("/environment").await.assert_ok().assert_see("live");
}

#[laravel::test]
async fn the_application_config_overrides_the_environment() {
    let app = configure()
        .with_env("SIMPLEPAY_SANDBOX", "false")
        .with_config(|config, _| {
            config.section_mut::<SimplePayConfig>().sandbox = true;
        })
        .create();

    app.get("/environment")
        .await
        .assert_ok()
        .assert_see("sandbox");
}

#[laravel::test]
#[should_panic(expected = "SIMPLEPAY_SANDBOX")]
fn a_malformed_setting_stops_the_startup() {
    configure().with_env("SIMPLEPAY_SANDBOX", "maybe").create();
}

#[laravel::test]
async fn the_application_can_replace_the_client() {
    let mut live = SimplePayConfig::default();
    live.sandbox = false;

    let app = configure()
        .with_services(move |services| {
            services.instance(SimplePay::new(&live));
        })
        .create();

    assert!(app.config().section::<SimplePayConfig>().sandbox);

    app.get("/environment").await.assert_ok().assert_see("live");
}

#[laravel::test]
fn the_environment_configures_the_merchant_accounts() {
    let app = configure()
        .with_envs([
            ("SIMPLEPAY_HUF_MERCHANT", "TEST_HUF_MERCHANT"),
            ("SIMPLEPAY_HUF_SECRET_KEY", "TEST_HUF_SECRET_KEY"),
        ])
        .create();

    let config = app.config().section::<SimplePayConfig>();

    assert_eq!(
        config.merchant(Currency::Huf).unwrap(),
        &Merchant::new("TEST_HUF_MERCHANT", "TEST_HUF_SECRET_KEY")
    );
    assert!(config.merchant(Currency::Eur).is_err());
}

#[laravel::test]
fn the_application_config_can_add_a_merchant_account() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<SimplePayConfig>().merchants.insert(
                Currency::Eur,
                Merchant::new("EUR_MERCHANT", "EUR_SECRET_KEY"),
            );
        })
        .create();

    let config = app.config().section::<SimplePayConfig>();

    assert_eq!(config.merchant(Currency::Eur).unwrap().id, "EUR_MERCHANT");
    assert_eq!(
        config.merchant_by_id("EUR_MERCHANT").unwrap().secret_key,
        "EUR_SECRET_KEY"
    );
}
