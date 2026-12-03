use laravel::config::Section;

/// The package's settings, read from the `SIMPLEPAY_*` environment variables.
///
/// An application changes single fields in its `with_config` callback, which runs after the
/// provider has read the environment.
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct SimplePayConfig {
    /// Whether API calls go to the SimplePay sandbox instead of the live system.
    #[env("SIMPLEPAY_SANDBOX", default = true)]
    pub sandbox: bool,
}
