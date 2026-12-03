//! The signatures SimplePay puts in the `Signature` header: the HMAC-SHA384 of a body's exact
//! bytes under the merchant's secret key, written in base64.
//!
//! A signature covers bytes, not JSON values. Sign the bytes you send, and verify the bytes you
//! received, before parsing them.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha384;

/// Signs `body` with the merchant's secret key.
///
/// Whitespace around the key is ignored, as a key pasted into an environment file often carries
/// some.
///
/// ```
/// use netipar_simplepay::signature;
///
/// let signature = signature::sign("test-secret-key", r#"{"orderRef":"ORD-001"}"#);
///
/// assert_eq!(signature, "3cYZmMI0WsX/X6KCNoEc7h13xbc2bvGoaiN+tNd7IYjVAjAQmdNbeTccu2Sp0pQx");
/// ```
#[must_use]
pub fn sign(secret_key: &str, body: impl AsRef<[u8]>) -> String {
    STANDARD.encode(mac(secret_key, body.as_ref()).finalize().into_bytes())
}

/// Whether `signature` is the signature of `body` under the merchant's secret key.
///
/// The comparison takes the same time whether or not the signatures match. A value that isn't
/// base64 never verifies.
///
/// ```
/// use netipar_simplepay::signature;
///
/// let body = r#"{"orderRef":"ORD-001"}"#;
/// let signature = signature::sign("test-secret-key", body);
///
/// assert!(signature::verify("test-secret-key", body, &signature));
/// assert!(!signature::verify("another-key", body, &signature));
/// ```
#[must_use]
pub fn verify(secret_key: &str, body: impl AsRef<[u8]>, signature: &str) -> bool {
    STANDARD.decode(signature).is_ok_and(|signature| {
        mac(secret_key, body.as_ref())
            .verify_slice(&signature)
            .is_ok()
    })
}

fn mac(secret_key: &str, body: &[u8]) -> Hmac<Sha384> {
    let mut mac = Hmac::<Sha384>::new_from_slice(secret_key.trim().as_bytes())
        .expect("HMAC accepts keys of any length");

    mac.update(body);

    mac
}
