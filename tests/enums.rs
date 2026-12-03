//! The enums, as SimplePay reads and writes their values.

use netipar_simplepay::{BackEvent, Currency, PaymentMethod, PaymentStatus, TransactionType};
use serde_json::{from_value, json, to_value};

#[test]
fn the_values_the_package_sends_are_written_as_simplepay_expects() {
    let currencies: Vec<_> = Currency::ALL.iter().map(|value| value.as_str()).collect();
    let methods: Vec<_> = PaymentMethod::ALL
        .iter()
        .map(|value| value.as_str())
        .collect();
    let types: Vec<_> = TransactionType::ALL
        .iter()
        .map(|value| value.as_str())
        .collect();

    assert_eq!(currencies, ["HUF", "EUR", "USD"]);
    assert_eq!(methods, ["CARD", "WIRE", "EAM"]);
    assert_eq!(types, ["CIT", "MIT", "REC"]);
}

#[test]
fn a_sent_value_serializes_to_its_text_and_back() {
    assert_eq!(to_value(Currency::Huf).unwrap(), json!("HUF"));
    assert_eq!(
        to_value([PaymentMethod::Card, PaymentMethod::Eam]).unwrap(),
        json!(["CARD", "EAM"])
    );
    assert_eq!(to_value(TransactionType::Mit).unwrap(), json!("MIT"));

    assert_eq!(from_value::<Currency>(json!("EUR")).unwrap(), Currency::Eur);
    assert_eq!(Currency::Usd.to_string(), "USD");
}

#[test]
fn a_currency_outside_the_set_is_an_error() {
    let error = from_value::<Currency>(json!("GBP")).unwrap_err();

    assert!(error.to_string().contains("GBP"), "{error}");
    assert!(from_value::<Currency>(json!("huf")).is_err());
}

#[test]
fn a_status_reads_every_value_simplepay_documents() {
    let statuses = [
        ("INIT", PaymentStatus::Init),
        ("FINISHED", PaymentStatus::Finished),
        ("AUTHORIZED", PaymentStatus::Authorized),
        ("NOTAUTHORIZED", PaymentStatus::NotAuthorized),
        ("INPAYMENT", PaymentStatus::InPayment),
        ("CANCELLED", PaymentStatus::Cancelled),
        ("TIMEOUT", PaymentStatus::Timeout),
        ("INFRAUD", PaymentStatus::InFraud),
        ("FRAUD", PaymentStatus::Fraud),
        ("REFUND", PaymentStatus::Refund),
        ("REVERSED", PaymentStatus::Reversed),
    ];

    for (text, status) in statuses {
        assert_eq!(from_value::<PaymentStatus>(json!(text)).unwrap(), status);
        assert_eq!(to_value(&status).unwrap(), json!(text));
        assert_eq!(status.to_string(), text);
    }
}

#[test]
fn a_back_event_reads_every_value_simplepay_documents() {
    let events = [
        ("SUCCESS", BackEvent::Success),
        ("FAIL", BackEvent::Fail),
        ("CANCEL", BackEvent::Cancel),
        ("TIMEOUT", BackEvent::Timeout),
        ("PENDING", BackEvent::Pending),
    ];

    for (text, event) in events {
        assert_eq!(from_value::<BackEvent>(json!(text)).unwrap(), event);
        assert_eq!(to_value(&event).unwrap(), json!(text));
    }
}

#[test]
fn a_value_simplepay_adds_later_is_kept_instead_of_failing() {
    let status = from_value::<PaymentStatus>(json!("SETTLED")).unwrap();
    let event = BackEvent::from("EXPIRED");

    assert_eq!(status, PaymentStatus::Unknown("SETTLED".to_owned()));
    assert_eq!(status.as_str(), "SETTLED");
    assert_eq!(to_value(&status).unwrap(), json!("SETTLED"));

    assert_eq!(event, BackEvent::Unknown("EXPIRED".to_owned()));
    assert_eq!(event.to_string(), "EXPIRED");
}
