//! Signatures, checked against the ones the PHP package produces.

use netipar_simplepay::signature;

const KEY: &str = "test-secret-key";
const BODY: &str = r#"{"orderRef":"ORD-001"}"#;

/// `(body, signature)` pairs under [`KEY`], taken from `Signature::generate` of the PHP package.
const PHP_SIGNATURES: &[(&str, &str)] = &[
    (
        BODY,
        "3cYZmMI0WsX/X6KCNoEc7h13xbc2bvGoaiN+tNd7IYjVAjAQmdNbeTccu2Sp0pQx",
    ),
    (
        r#"{"name":"Árvíztűrő tükörfúrógép"}"#,
        "lDUIhZlLLMHyJr6mTOLu4arXs6yPtRoTGoaw86gme7XCqaST4zpj7cVWplKDFi4q",
    ),
    (
        "",
        "TCsVLuJmBX7UzU7dOaX014KuEU8rg+nm9hM2rGlYpIXQnL8MVLUV/lyBzR5KJVvO",
    ),
];

#[test]
fn signs_a_body_as_the_php_package_does() {
    for (body, expected) in PHP_SIGNATURES {
        assert_eq!(signature::sign(KEY, body), *expected, "body: {body}");
        assert!(signature::verify(KEY, body, expected), "body: {body}");
    }
}

#[test]
fn ignores_whitespace_around_the_secret_key() {
    assert_eq!(
        signature::sign("  test-secret-key \n", BODY),
        signature::sign(KEY, BODY),
    );
}

#[test]
fn signs_bytes_as_well_as_text() {
    assert_eq!(
        signature::sign(KEY, BODY.as_bytes()),
        signature::sign(KEY, BODY)
    );
}

#[test]
fn rejects_a_signature_made_with_another_key() {
    let signature = signature::sign(KEY, BODY);

    assert!(!signature::verify("wrong-key", BODY, &signature));
}

#[test]
fn rejects_a_signature_of_another_body() {
    let signature = signature::sign(KEY, BODY);

    assert!(!signature::verify(
        KEY,
        r#"{"orderRef":"ORD-002"}"#,
        &signature
    ));
}

#[test]
fn rejects_what_is_not_a_whole_signature() {
    let signature = signature::sign(KEY, BODY);

    assert!(!signature::verify(KEY, BODY, "invalid-signature"));
    assert!(!signature::verify(KEY, BODY, ""));
    assert!(!signature::verify(KEY, BODY, &signature[..60]));
    assert!(!signature::verify(KEY, BODY, &format!("{signature} ")));
}
