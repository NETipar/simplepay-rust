//! The events the IPN route dispatches. Listen to them to act on a payment's outcome.

use laravel::event::Event;

use crate::IpnMessage;

/// Defines an event that carries the IPN it was dispatched for.
macro_rules! ipn_events {
    ($( $(#[$meta:meta])* $name:ident, )+) => {
        $(
            $(#[$meta])*
            #[derive(Debug, Clone, Event)]
            pub struct $name {
                /// The notification SimplePay sent.
                pub ipn: IpnMessage,
            }
        )+
    };
}

ipn_events! {
    /// An IPN arrived and its signature is valid. Dispatched for every IPN, before the event of
    /// its status.
    IpnReceived,
    /// The payment succeeded (`FINISHED`).
    PaymentSucceeded,
    /// A two-step payment was authorized (`AUTHORIZED`): the amount is reserved.
    PaymentAuthorized,
    /// The authorization failed (`NOTAUTHORIZED`).
    PaymentFailed,
    /// The payment was cancelled (`CANCELLED`).
    PaymentCancelled,
    /// The payment timed out (`TIMEOUT`).
    PaymentTimedOut,
    /// The payment was refunded (`REFUND`).
    PaymentRefunded,
}
