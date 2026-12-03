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

/// The worked example of SimplePay's developer documentation (section 3.2): the published key of
/// the public sandbox merchant `PUBLICTESTHUF`, a start request, and its signature.
#[test]
fn signs_the_example_of_the_official_documentation() {
    let key = "FxDa5w314kLlNseq2sKuVwaqZshZT5d6";
    let body = concat!(
        r#"{"salt":"f2dbffcef9a3ab94b618ddb59f0da637","merchant":"PUBLICTESTHUF","#,
        r#""orderRef":"1853354717597262343977","currency":"HUF","#,
        r#""customerEmail":"sdk_test@simplepay.com","language":"HU","#,
        r#""sdkVersion":"SimplePay_PHP_SDK_2.1.5_250731:819df13a2304433007f4e3159610f623","#,
        r#""methods":["CARD"],"total":"25","timeout":"2025-10-06T07:00:34+02:00","#,
        r#""url":"https:\/\/sdk.simplepay.hu\/back.php"}"#,
    );
    let expected = "ioi43JEN1utnzPTdJGjuU7we8zgyWh7s0NILYgN0PYLej3OnyjFohbI3YZ747J0v";

    assert_eq!(signature::sign(key, body), expected);
    assert!(signature::verify(key, body, expected));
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
