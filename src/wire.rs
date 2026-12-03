//! What the services share when they build a request body.

use std::time::Duration;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::Error;

/// A request as the JSON object the client completes and signs.
pub(crate) fn object(request: &impl Serialize) -> Result<Map<String, Value>, Error> {
    Ok(serde_json::from_value(serde_json::to_value(request)?)?)
}

/// The moment `after` from now, as SimplePay reads a time: ISO 8601 with a UTC offset.
pub(crate) fn deadline(after: Duration) -> String {
    laravel::now()
        .saturating_add(after)
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string()
}

/// The current moment, as SimplePay reads a time.
pub(crate) fn now() -> String {
    deadline(Duration::ZERO)
}

/// Sets `key` to the moment `after` from now, unless the body already names one.
pub(crate) fn default_deadline(body: &mut Map<String, Value>, key: &str, after: Duration) {
    if !body.contains_key(key) {
        body.insert(key.to_owned(), deadline(after).into());
    }
}

/// A random string of 32 hexadecimal characters.
pub(crate) fn random_hex() -> String {
    laravel::str::uuid().simple().to_string()
}
