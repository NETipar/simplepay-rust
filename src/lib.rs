#![doc = include_str!("../README.md")]

mod config;
mod enums;
mod error;
mod error_code;
mod provider;
pub mod signature;
mod simplepay;

pub use config::{ApiUrls, GooglePayConfig, Merchant, SimplePayConfig};
pub use enums::{BackEvent, Currency, PaymentMethod, PaymentStatus, TransactionType};
pub use error::{ApiError, Error};
pub use error_code::ErrorCode;
pub use provider::SimplePayServiceProvider;
pub use simplepay::SimplePay;

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
