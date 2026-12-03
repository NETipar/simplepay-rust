#![doc = include_str!("../README.md")]

mod auto_payment;
mod card_storage;
mod client;
mod config;
mod dto;
mod enums;
mod error;
mod error_code;
mod events;
mod http;
mod payment;
mod provider;
mod rtp;
pub mod signature;
mod simplepay;
mod wire;

pub use auto_payment::AutoPaymentService;
pub use card_storage::CardStorageService;
pub use config::{ApiUrls, GooglePayConfig, Merchant, SimplePayConfig};
pub use dto::{
    Address, ApplePayDoRequest, ApplePayStartRequest, AutoPaymentRequest, BackResponse,
    BrowserData, CardData, CardStorageDoRequest, EamStartRequest, FinishRequest, FinishResponse,
    GooglePayButtonConfig, GooglePayDoRequest, GooglePayResponse, IpnMessage, Item, PaymentRequest,
    PaymentResponse, QueryResponse, Recurring, RecurringRequest, RedirectUrls, RefundRequest,
    RefundResponse, RtpDoRequest, RtpPayment, RtpQuery, RtpRef, RtpRefundRequest, RtpStartRequest,
    StatusResponse, ThreeDsExternal, TransactionRef,
};
pub use enums::{BackEvent, Currency, PaymentMethod, PaymentStatus, TransactionType};
pub use error::{ApiError, Error};
pub use error_code::ErrorCode;
pub use events::{
    IpnReceived, PaymentAuthorized, PaymentCancelled, PaymentFailed, PaymentRefunded,
    PaymentSucceeded, PaymentTimedOut,
};
pub use http::{BackQuery, BackResponder, back, ipn};
pub use payment::PaymentService;
pub use provider::SimplePayServiceProvider;
pub use rtp::RtpService;
/// The decimal type of amounts, re-exported so an application needs no dependency of its own.
pub use rust_decimal::Decimal;
pub use simplepay::SimplePay;

/// The Markdown guides under `docs/`, compiled as doctests. See `build.rs`.
#[cfg(doctest)]
mod guides {
    include!(concat!(env!("OUT_DIR"), "/guides.rs"));
}
