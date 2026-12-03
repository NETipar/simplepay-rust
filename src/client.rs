//! Sends signed requests to SimplePay and checks what comes back.

use laravel::http::client::Client as HttpClient;
use serde_json::{Map, Value};

use crate::{ApiError, Error, ErrorCode, Merchant, signature, wire};

/// The client identifier every request carries, as the official SDKs send theirs.
pub(crate) const SDK_VERSION: &str = "SimplePay_Rust_SDK_2.1_Laravel";

/// The `tracing` target of the request and response logs.
const LOG_TARGET: &str = "netipar_simplepay";

/// Body fields whose values never reach the log.
const MASKED_KEYS: [&str; 11] = [
    "number",
    "expiry",
    "cvc",
    "cardSecret",
    "token",
    "tokens",
    "googlePayToken",
    "applePayToken",
    "xid",
    "cavv",
    "customerBankAccount",
];

#[derive(Debug, Clone)]
pub(crate) struct Client {
    http: HttpClient,
}

impl Client {
    pub(crate) fn new() -> Self {
        Self {
            http: HttpClient::new(),
        }
    }

    /// Posts `body` to `url` for the merchant, and returns the JSON SimplePay answers with.
    ///
    /// The body gets the merchant's identifier, a salt, and the SDK version, unless it already has
    /// them. The request is signed with the merchant's secret key, and the response must carry a
    /// signature that verifies with it.
    pub(crate) async fn post(
        &self,
        url: &str,
        mut body: Map<String, Value>,
        merchant: &Merchant,
    ) -> Result<Value, Error> {
        body.insert("merchant".to_owned(), merchant.id.clone().into());
        // The salt makes two otherwise equal bodies differ.
        body.entry("salt")
            .or_insert_with(|| wire::random_hex().into());
        body.entry("sdkVersion")
            .or_insert_with(|| SDK_VERSION.into());

        // The signature covers these exact bytes, so they are what goes on the wire.
        let json = serde_json::to_vec(&body)?;
        let signature = signature::sign(&merchant.secret_key, &json);

        log("SimplePay request", url, &Value::Object(body));

        let response = self
            .http
            .post(url)
            .header("Signature", signature)
            .body(json, "application/json")
            .await
            .map_err(Error::Transport)?;

        if !response.successful() {
            return Err(Error::Http {
                status: response.status().as_u16(),
                body: response.text().into_owned(),
            });
        }

        // SimplePay signs every response, so one without a signature is refused too.
        let verified = response.header("Signature").is_some_and(|signature| {
            signature::verify(&merchant.secret_key, response.bytes(), signature)
        });

        if !verified {
            return Err(Error::InvalidSignature);
        }

        let data: Value = serde_json::from_slice(response.bytes())?;

        log("SimplePay response", url, &data);

        match error_codes(&data) {
            Some(codes) => Err(ApiError::new(codes, data).into()),
            None => Ok(data),
        }
    }
}

/// The codes of a response's `errorCodes` list, if it has any. SimplePay sends a code as a number
/// or as text.
fn error_codes(data: &Value) -> Option<Vec<ErrorCode>> {
    let codes = data.get("errorCodes")?.as_array()?;

    if codes.is_empty() {
        return None;
    }

    Some(
        codes
            .iter()
            .filter_map(|code| match code {
                Value::Number(number) => number.as_u64(),
                Value::String(text) => text.trim().parse().ok(),
                _ => None,
            })
            .filter_map(|code| u32::try_from(code).ok())
            .map(ErrorCode::new)
            .collect(),
    )
}

/// Writes a debug event with the body, card data and tokens masked. Enable it with a log level
/// such as `LOG_LEVEL=info,netipar_simplepay=debug`.
fn log(message: &'static str, url: &str, data: &Value) {
    if tracing::enabled!(target: LOG_TARGET, tracing::Level::DEBUG) {
        tracing::debug!(target: LOG_TARGET, url, data = %mask(data), "{message}");
    }
}

fn mask(value: &Value) -> Value {
    match value {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| {
                let value = if MASKED_KEYS.contains(&key.as_str()) {
                    Value::from("[masked]")
                } else {
                    mask(value)
                };

                (key.clone(), value)
            })
            .collect::<Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(mask).collect::<Vec<_>>().into(),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn masks_card_data_and_tokens_at_any_depth() {
        let body = json!({
            "orderRef": "AUTO-1",
            "cardSecret": "secret",
            "token": "SPT-1",
            "tokens": ["SPT-1", "SPT-2"],
            "cardData": {"number": "4908366099900425", "expiry": "0130", "cvc": "123", "holder": "Test Holder"},
            "3DSecExternal": {"xid": "01234567980123456789", "eci": "01", "cavv": "ABCDEF"},
            "transactions": [{"orderRef": "RTP-1", "customerBankAccount": "002000041111111111111111"}],
            "items": [{"title": "Product", "applePayToken": "apple", "googlePayToken": "google"}],
        });

        assert_eq!(
            mask(&body),
            json!({
                "orderRef": "AUTO-1",
                "cardSecret": "[masked]",
                "token": "[masked]",
                "tokens": "[masked]",
                "cardData": {"number": "[masked]", "expiry": "[masked]", "cvc": "[masked]", "holder": "Test Holder"},
                "3DSecExternal": {"xid": "[masked]", "eci": "01", "cavv": "[masked]"},
                "transactions": [{"orderRef": "RTP-1", "customerBankAccount": "[masked]"}],
                "items": [{"title": "Product", "applePayToken": "[masked]", "googlePayToken": "[masked]"}],
            })
        );
    }

    #[test]
    fn reads_error_codes_written_as_numbers_or_text() {
        assert_eq!(
            error_codes(&json!({"errorCodes": [5083, "5011"]})),
            Some(vec![ErrorCode::new(5083), ErrorCode::new(5011)])
        );
        assert_eq!(error_codes(&json!({"errorCodes": []})), None);
        assert_eq!(error_codes(&json!({"transactionId": 1})), None);
    }
}
