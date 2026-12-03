/// Names a transaction either way SimplePay knows it.
///
/// The methods that take one accept the identifier or the order reference directly:
///
/// ```
/// use netipar_simplepay::TransactionRef;
///
/// assert_eq!(TransactionRef::from(502_272_810), TransactionRef::Id(502_272_810));
/// assert_eq!(TransactionRef::from("ORDER-1"), TransactionRef::OrderRef("ORDER-1".to_owned()));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TransactionRef {
    /// The identifier SimplePay gave the transaction.
    Id(u64),
    /// Your own order reference, sent when the payment started.
    OrderRef(String),
}

impl From<u64> for TransactionRef {
    fn from(id: u64) -> Self {
        Self::Id(id)
    }
}

impl From<&str> for TransactionRef {
    fn from(order_ref: &str) -> Self {
        Self::OrderRef(order_ref.to_owned())
    }
}

impl From<String> for TransactionRef {
    fn from(order_ref: String) -> Self {
        Self::OrderRef(order_ref)
    }
}
