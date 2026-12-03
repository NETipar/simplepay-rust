use serde::Serialize;

/// A billing or delivery address of the customer.
///
/// ```
/// use netipar_simplepay::Address;
///
/// let address = Address::new("John Doe", "hu", "Budapest", "1111", "Main Street 1")
///     .company("Example Ltd.")
///     .phone("+36201234567");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
// The fields carry SimplePay's names, and one of them is `address`.
#[allow(clippy::struct_field_names)]
pub struct Address {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    company: Option<String>,
    country: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<String>,
    city: String,
    zip: String,
    address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    address2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<String>,
}

impl Address {
    /// An address with the fields SimplePay requires: the name, the two-letter country code, the
    /// city, the postal code, and the street address.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        country: impl Into<String>,
        city: impl Into<String>,
        zip: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            company: None,
            country: country.into(),
            state: None,
            city: city.into(),
            zip: zip.into(),
            address: address.into(),
            address2: None,
            phone: None,
        }
    }

    setters! {
        /// The second line of the street address.
        address2: String,
        /// The state or county.
        state: String,
        /// The company's name.
        company: String,
        /// The phone number.
        phone: String,
    }
}
