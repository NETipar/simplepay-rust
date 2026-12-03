//! The bodies of SimplePay's requests and responses.
//!
//! A request serializes to the field names of the official SimplePay SDK samples. The client adds
//! what every request shares: the merchant, the salt, and the SDK version.

/// Defines the chainable setters of a request's optional fields.
macro_rules! setters {
    ($( $(#[$meta:meta])* $name:ident: $type:ty, )+) => {
        $(
            $(#[$meta])*
            #[must_use]
            pub fn $name(mut self, $name: impl Into<$type>) -> Self {
                self.$name = Some($name.into());
                self
            }
        )+
    };
}

/// Defines the chainable setters of a request's fields that have a default value.
macro_rules! default_setters {
    ($( $(#[$meta:meta])* $name:ident: $type:ty, )+) => {
        $(
            $(#[$meta])*
            #[must_use]
            pub fn $name(mut self, $name: impl Into<$type>) -> Self {
                self.$name = $name.into();
                self
            }
        )+
    };
}

mod address;
mod apple_pay;
mod auto_payment;
mod back;
mod browser;
mod card_storage;
mod eam;
mod finish;
mod google_pay;
mod ipn;
mod item;
mod lenient;
mod payment;
mod query;
mod recurring;
mod redirect_urls;
mod refund;
mod rtp;
mod secret;
mod status;
mod transaction_ref;

pub use address::Address;
pub use apple_pay::{ApplePayDoRequest, ApplePayStartRequest};
pub use auto_payment::{AutoPaymentRequest, CardData, ThreeDsExternal};
pub use back::BackResponse;
pub use browser::BrowserData;
pub use card_storage::{CardStorageDoRequest, RecurringRequest};
pub use eam::EamStartRequest;
pub use finish::{FinishRequest, FinishResponse};
pub use google_pay::{GooglePayButtonConfig, GooglePayDoRequest, GooglePayResponse};
pub use ipn::IpnMessage;
pub use item::Item;
pub use payment::{PaymentRequest, PaymentResponse};
pub use query::QueryResponse;
pub use recurring::Recurring;
pub use redirect_urls::RedirectUrls;
pub use refund::{RefundRequest, RefundResponse};
pub use rtp::{RtpDoRequest, RtpPayment, RtpQuery, RtpRef, RtpRefundRequest, RtpStartRequest};
pub use status::StatusResponse;
pub use transaction_ref::TransactionRef;
