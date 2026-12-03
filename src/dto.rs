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

mod address;
mod finish;
mod item;
mod lenient;
mod payment;
mod query;
mod recurring;
mod redirect_urls;
mod refund;
mod status;
mod transaction_ref;

pub use address::Address;
pub use finish::{FinishRequest, FinishResponse};
pub use item::Item;
pub use payment::{PaymentRequest, PaymentResponse};
pub use query::QueryResponse;
pub use recurring::Recurring;
pub use redirect_urls::RedirectUrls;
pub use refund::{RefundRequest, RefundResponse};
pub use status::StatusResponse;
pub use transaction_ref::TransactionRef;
