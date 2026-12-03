//! Error codes and the errors that carry them. The expected texts are the PHP package's.

use netipar_simplepay::{ApiError, Error, ErrorCode};
use serde_json::{Value, from_value, json, to_value};

#[test]
fn a_known_code_has_its_constant_and_description() {
    let code = ErrorCode::new(3004);

    assert_eq!(code, ErrorCode::THREE_DS_CHALLENGE_REDIRECT);
    assert_eq!(code.code(), 3004);
    assert_eq!(code.description(), Some("Redirect 3DS challenge folyamán"));
    assert_eq!(code.to_string(), "[3004] Redirect 3DS challenge folyamán");
}

#[test]
fn the_first_and_the_last_code_of_the_list_are_known() {
    assert_eq!(
        ErrorCode::GENERAL_ERROR.description(),
        Some("Általános hibakód")
    );
    assert_eq!(ErrorCode::GENERAL_ERROR.code(), 999);
    assert_eq!(
        ErrorCode::SETTLEMENT_GENERAL_ERROR.description(),
        Some("Általános hiba")
    );
    assert_eq!(ErrorCode::SETTLEMENT_GENERAL_ERROR.code(), 7999);
}

#[test]
fn an_unknown_code_is_still_a_code() {
    let code = ErrorCode::new(99999);

    assert_eq!(code.description(), None);
    assert_eq!(code.to_string(), "[99999] Ismeretlen hibakód");
}

#[test]
fn a_code_is_a_plain_number_in_json() {
    let codes: Vec<ErrorCode> = from_value(json!([5083, 99999])).unwrap();

    assert_eq!(
        codes,
        [ErrorCode::TOKEN_TIMES_REQUIRED, ErrorCode::new(99999)]
    );
    assert_eq!(to_value(&codes).unwrap(), json!([5083, 99999]));
    assert_eq!(u32::from(ErrorCode::from(5083)), 5083);
}

#[test]
fn an_api_error_lists_its_codes_with_their_descriptions() {
    let error = ApiError::new([5083_u32, 5044], Value::Null);

    assert_eq!(
        error.codes(),
        [
            ErrorCode::TOKEN_TIMES_REQUIRED,
            ErrorCode::RECURRING_NOT_ENABLED
        ]
    );
    assert!(error.has(5083));
    assert!(error.has(ErrorCode::RECURRING_NOT_ENABLED));
    assert!(!error.has(9999));
    assert_eq!(
        error.to_string(),
        "[5083] Token times szükséges; [5044] Recurring nincs engedélyezve"
    );
}

#[test]
fn an_api_error_names_an_unknown_code() {
    let error = ApiError::new([99999_u32], Value::Null);

    assert_eq!(error.to_string(), "[99999] Ismeretlen hibakód");
}

#[test]
fn an_api_error_keeps_the_response_body() {
    let body = json!({
        "errorCodes": [3004],
        "redirectUrl": "https://sandbox.simplepay.hu/3ds/challenge",
        "transactionId": 123_456,
    });

    let error = ApiError::new([ErrorCode::THREE_DS_CHALLENGE_REDIRECT], body);

    assert!(error.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT));
    assert_eq!(
        error.body()["redirectUrl"],
        "https://sandbox.simplepay.hu/3ds/challenge"
    );
}

#[test]
fn the_package_error_reads_as_the_api_error_it_wraps() {
    let error = Error::from(ApiError::new([5044_u32], Value::Null));

    assert_eq!(error.to_string(), "[5044] Recurring nincs engedélyezve");
    assert!(matches!(error, Error::Api(api) if api.has(5044)));
}
