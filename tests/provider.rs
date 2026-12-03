//! The service provider, wired into a host application through the native lifecycle.

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use netipar_simplepay::{SimplePay, SimplePayConfig, SimplePayServiceProvider};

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
    let mut live = create().config().section::<SimplePayConfig>().clone();
    live.sandbox = false;

    let app = configure()
        .with_services(move |services| {
            services.instance(SimplePay::new(&live));
        })
        .create();

    assert!(app.config().section::<SimplePayConfig>().sandbox);

    app.get("/environment").await.assert_ok().assert_see("live");
}
