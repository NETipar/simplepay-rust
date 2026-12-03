use rust_decimal::Decimal;
use serde::Serialize;

/// A line of the order, shown to the customer on the payment page.
///
/// ```
/// use netipar_simplepay::Item;
///
/// let item = Item::new("Product", 1500)
///     .quantity(2)
///     .description("Blue, size M");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    reference: Option<String>,
    title: String,
    #[serde(rename = "desc", skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(rename = "amount")]
    quantity: u32,
    #[serde(serialize_with = "rust_decimal::serde::float::serialize")]
    price: Decimal,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "rust_decimal::serde::float_option::serialize"
    )]
    tax: Option<Decimal>,
}

impl Item {
    /// One piece of an item with the given title and unit price.
    #[must_use]
    pub fn new(title: impl Into<String>, price: impl Into<Decimal>) -> Self {
        Self {
            reference: None,
            title: title.into(),
            description: None,
            quantity: 1,
            price: price.into(),
            tax: None,
        }
    }

    /// How many pieces the order has of the item. SimplePay calls it `amount`.
    #[must_use]
    pub fn quantity(mut self, quantity: u32) -> Self {
        self.quantity = quantity;
        self
    }

    setters! {
        /// Your own identifier of the item, sent as `ref`.
        reference: String,
        /// A longer description, sent as `desc`.
        description: String,
        /// The tax of the item.
        tax: Decimal,
    }
}
