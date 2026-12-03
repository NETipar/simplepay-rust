//! The fixed sets of values SimplePay's API uses, as it writes them in request and response
//! bodies.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// Defines an enum of values the package sends. Reading a value outside the set is an error.
macro_rules! closed_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident => $wire:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every value of the set.
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )+ ];

            /// The value as SimplePay writes it.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $wire, )+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = String::deserialize(deserializer)?;

                match value.as_str() {
                    $( $wire => Ok(Self::$variant), )+
                    _ => Err(de::Error::unknown_variant(&value, &[ $( $wire, )+ ])),
                }
            }
        }
    };
}

/// Defines an enum of values SimplePay sends. A value the package doesn't know yet is kept in
/// `Unknown`, so a new value never breaks reading a response or a notification.
macro_rules! open_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident => $wire:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
            /// A value this version of the package doesn't know, as SimplePay sent it.
            Unknown(String),
        }

        impl $name {
            /// The value as SimplePay writes it.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    $( Self::$variant => $wire, )+
                    Self::Unknown(value) => value,
                }
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                match value {
                    $( $wire => Self::$variant, )+
                    _ => Self::Unknown(value.to_owned()),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(Self::from(String::deserialize(deserializer)?.as_str()))
            }
        }
    };
}

closed_enum! {
    /// A currency a merchant account settles in. Each currency has a merchant account of its own.
    pub enum Currency {
        /// Hungarian forint.
        Huf => "HUF",
        /// Euro.
        Eur => "EUR",
        /// United States dollar.
        Usd => "USD",
    }
}

closed_enum! {
    /// A way the customer may pay, offered on the SimplePay payment page.
    pub enum PaymentMethod {
        /// Bank card.
        Card => "CARD",
        /// Bank transfer.
        Wire => "WIRE",
        /// Instant payment through the customer's banking app (qvik).
        Eam => "EAM",
    }
}

closed_enum! {
    /// Who starts a card transaction with a stored card.
    pub enum TransactionType {
        /// Customer-initiated: the customer is present and may be asked to authenticate.
        Cit => "CIT",
        /// Merchant-initiated: the merchant charges the card without the customer.
        Mit => "MIT",
        /// A recurring payment the customer agreed to in advance.
        Rec => "REC",
    }
}

open_enum! {
    /// The state of a transaction.
    pub enum PaymentStatus {
        /// The transaction was created in SimplePay's system.
        Init => "INIT",
        /// The payment succeeded and the amount is charged.
        Finished => "FINISHED",
        /// The card is authorized and the amount is reserved. A two-step payment stays in this
        /// state until it's finished.
        Authorized => "AUTHORIZED",
        /// The authorization failed.
        NotAuthorized => "NOTAUTHORIZED",
        /// The payment is in progress: the customer pressed the pay button.
        InPayment => "INPAYMENT",
        /// The customer cancelled the payment.
        Cancelled => "CANCELLED",
        /// The transaction timed out before the customer started to pay.
        Timeout => "TIMEOUT",
        /// The transaction is under fraud review.
        InFraud => "INFRAUD",
        /// The transaction is suspected to be fraud.
        Fraud => "FRAUD",
        /// The transaction was refunded.
        Refund => "REFUND",
        /// The reservation of a two-step payment was released, or a Request to Pay was reversed.
        Reversed => "REVERSED",
    }
}

open_enum! {
    /// What happened on the payment page, as SimplePay reports it when it sends the customer back.
    pub enum BackEvent {
        /// The payment succeeded.
        Success => "SUCCESS",
        /// The payment failed.
        Fail => "FAIL",
        /// The customer cancelled the payment.
        Cancel => "CANCEL",
        /// The transaction timed out.
        Timeout => "TIMEOUT",
        /// Request to Pay only: the customer gave a bank account, and the transfer hasn't arrived
        /// yet.
        Pending => "PENDING",
    }
}
