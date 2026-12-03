#![doc = include_str!("../README.md")]

mod client;
mod config;
mod dto;
mod enums;
mod error;
mod error_code;
mod payment;
mod provider;
pub mod signature;
mod simplepay;

pub use config::{ApiUrls, GooglePayConfig, Merchant, SimplePayConfig};
pub use dto::{
    Address, FinishRequest, FinishResponse, Item, PaymentRequest, PaymentResponse, QueryResponse,
    Recurring, RedirectUrls, RefundRequest, RefundResponse, StatusResponse, TransactionRef,
};
pub use enums::{BackEvent, Currency, PaymentMethod, PaymentStatus, TransactionType};
pub use error::{ApiError, Error};
pub use error_code::ErrorCode;
pub use payment::PaymentService;
pub use provider::SimplePayServiceProvider;
/// The decimal type of amounts, re-exported so an application needs no dependency of its own.
pub use rust_decimal::Decimal;
pub use simplepay::SimplePay;

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
