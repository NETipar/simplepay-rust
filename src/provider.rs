use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::{SimplePay, SimplePayConfig};

/// Registers the package with an application.
///
/// Add it in the application's `with_providers` callback. It reads [`SimplePayConfig`] from the
/// environment and registers the [`SimplePay`] client as a singleton.
#[derive(Debug, Clone, Copy, Default)]
pub struct SimplePayServiceProvider;

impl ServiceProvider for SimplePayServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        // The factory runs on first use, so it sees the application's final configuration.
        app.singleton(async |app| Ok(SimplePay::new(app.config().section::<SimplePayConfig>())));
    }
}
