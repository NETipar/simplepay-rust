use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::{BackResponder, SimplePay, SimplePayConfig, http};

/// Registers the package with an application.
///
/// Add it in the application's `with_providers` callback. It reads [`SimplePayConfig`] from the
/// environment, registers the [`SimplePay`] client as a singleton, and adds two routes:
///
/// - `POST /simplepay/ipn` ([`ipn`](crate::ipn)), without a session or CSRF protection, for
///   SimplePay's notifications. Set its URL in SimplePay's merchant control panel.
/// - `GET /simplepay/back` ([`back`](crate::back)), in the `web` group, where SimplePay sends the
///   customer back. An application decides what the customer sees there with a
///   [`BackResponder`].
///
/// With the `assets` feature, it also serves SimplePay's logos under `/vendor/simplepay`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SimplePayServiceProvider;

impl ServiceProvider for SimplePayServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(SimplePayConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        // The factory runs on first use, so it sees the application's final configuration.
        app.singleton(async |app| Ok(SimplePay::new(app.config().section::<SimplePayConfig>())));
        app.singleton(async |_| Ok(BackResponder::default()));

        app.routing()
            .routes(|route| {
                route.post("/simplepay/ipn", http::ipn);
            })
            .web(|route| {
                route.get("/simplepay/back", http::back);
            });

        #[cfg(feature = "assets")]
        app.routing().assets("simplepay", laravel::embed!("public"));
    }
}
