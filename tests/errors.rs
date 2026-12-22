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
fn the_guides_list_every_code_with_its_constant_and_description() {
    let english = documented_codes(include_str!("../docs/en/error-codes.md"));
    let hungarian = documented_codes(include_str!("../docs/hu/hibakodok.md"));

    assert_eq!(english.len(), 390);
    assert_eq!(hungarian.len(), 390);

    for ((code, constant, _), (hungarian_code, hungarian_constant, description)) in
        english.iter().zip(&hungarian)
    {
        assert_eq!((code, constant), (hungarian_code, hungarian_constant));
        assert_eq!(ErrorCode::new(*code).description(), Some(*description));
    }
}

/// The rows of a guide's code tables: the code, its constant and its description.
fn documented_codes(guide: &str) -> Vec<(u32, &str, &str)> {
    guide
        .lines()
        .filter_map(|line| {
            let mut cells = line.trim_matches('|').splitn(3, '|').map(str::trim);

            Some((cells.next()?.parse().ok()?, cells.next()?, cells.next()?))
        })
        .collect()
}

#[test]
fn a_code_only_the_english_documentation_lists_is_known() {
    assert_eq!(ErrorCode::CARD_TYPE_NOT_ALLOWED.code(), 2070);
    assert_eq!(
        ErrorCode::CARD_TYPE_NOT_ALLOWED.description(),
        Some("Nem engedélyezett vagy nem felismerhető kártyatípus")
    );
    assert_eq!(ErrorCode::THREE_DS_VERSION_UNDETERMINED.code(), 3307);
    assert_eq!(ErrorCode::INVALID_BROWSER_TZ.code(), 5519);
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
