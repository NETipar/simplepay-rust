#![doc = include_str!("../README.md")]

mod config;
mod provider;
mod simplepay;

pub use config::SimplePayConfig;
pub use provider::SimplePayServiceProvider;
pub use simplepay::SimplePay;

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
