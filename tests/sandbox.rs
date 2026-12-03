//! A smoke test against SimplePay's real sandbox. The tests are ignored by default: they need the
//! network and a sandbox merchant account.
//!
//! SimplePay publishes demo merchant accounts for testing before a contract, in its "Demo data"
//! document. The tests are written for them: an account of your own passes the tests of the
//! services it has. Give the account in the environment and name the ignored tests:
//!
//! ```sh
//! SIMPLEPAY_HUF_MERCHANT=... SIMPLEPAY_HUF_SECRET_KEY=... \
//!     cargo test --test sandbox -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The euro test also runs when `SIMPLEPAY_EUR_MERCHANT` and `SIMPLEPAY_EUR_SECRET_KEY` are set.
//!
//! The tests start transactions and never pay them: paying takes a browser. So they don't cover
//! what needs a paid transaction (a refund, finishing a two-step payment, an IPN), a stored card
//! or a wallet token. What they do cover: SimplePay accepts the requests as the package sends
//! them, signs every response, and answers in the shape the package reads.

use std::fmt::Debug;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, CardStorageDoRequest, Currency, Decimal, EamStartRequest, Error, ErrorCode,
    FinishRequest, Item, PaymentRequest, PaymentStatus, Recurring, RecurringRequest, RtpDoRequest,
    RtpPayment, RtpQuery, RtpRef, RtpRefundRequest, RtpStartRequest, SimplePay,
    SimplePayServiceProvider, TransactionType,
};

const EMAIL: &str = "sdk_test@simplepay.com";
const BACK_URL: &str = "https://example.com/simplepay/back";
const NAME: &str = "SimplePay V2 Tester";

/// An application that talks to the sandbox with the merchant accounts of the environment.
fn create() -> Application {
    let variable = |name: &str| {
        std::env::var(name)
            .ok()
            .map(|value| (name.to_owned(), value))
    };

    let merchants = [
        "SIMPLEPAY_HUF_MERCHANT",
        "SIMPLEPAY_HUF_SECRET_KEY",
        "SIMPLEPAY_EUR_MERCHANT",
        "SIMPLEPAY_EUR_SECRET_KEY",
    ]
    .into_iter()
    .filter_map(variable);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(
            [("SIMPLEPAY_SANDBOX".to_owned(), "true".to_owned())]
                .into_iter()
                .chain(merchants),
        )
        .with_providers(|providers| {
            providers.add(SimplePayServiceProvider);
        })
        .create()
}

/// The package's entry point, with a forint merchant account.
async fn simplepay(app: &Application) -> SimplePay {
    let simplepay = app.resolve::<SimplePay>().await;

    assert!(
        simplepay.config().merchant(Currency::Huf).is_ok(),
        "set SIMPLEPAY_HUF_MERCHANT and SIMPLEPAY_HUF_SECRET_KEY to run the sandbox tests"
    );

    (*simplepay).clone()
}

/// An order reference no earlier run has used.
fn order_ref(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_nanos();

    format!("{prefix}-{nanos}")
}

/// The error codes SimplePay refused a call with.
///
/// Anything else fails the test: a call that succeeded, and a response that isn't signed or isn't
/// the JSON SimplePay sends.
fn refused<T: Debug>(result: Result<T, Error>) -> Vec<ErrorCode> {
    match result {
        Err(Error::Api(error)) => {
            println!("refused: {error}");
            error.codes().to_vec()
        }
        other => panic!("expected SimplePay to refuse the call, got {other:?}"),
    }
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_payment_starts_is_read_and_is_cancelled(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();
    let order_ref = order_ref("rust-smoke");

    let started = payment
        .start(&PaymentRequest::new(
            Currency::Huf,
            25,
            order_ref.as_str(),
            EMAIL,
            "HU",
            BACK_URL,
        ))
        .await
        .unwrap();

    println!("started: {started:?}");
    assert!(started.transaction_id > 0);
    assert!(
        started.payment_url.starts_with("https://"),
        "{}",
        started.payment_url
    );
    assert!(started.timeout.is_some());
    assert_eq!(started.tokens, Vec::<String>::new());

    let status = payment
        .status(Currency::Huf, started.transaction_id)
        .await
        .unwrap();

    println!("status: {status:?}");
    assert_eq!(status.transaction_id, started.transaction_id);
    assert_eq!(status.order_ref, order_ref);
    assert_eq!(status.status, PaymentStatus::Init);
    assert!(!status.end_state);

    let queried = payment
        .query(Currency::Huf, order_ref.as_str())
        .await
        .unwrap();

    println!("queried: {queried:?}");
    assert_eq!(queried.transaction_id, started.transaction_id);
    assert_eq!(queried.status, PaymentStatus::Init);
    assert_eq!(queried.total, Decimal::from(25));
    assert_eq!(queried.currency, Currency::Huf);

    let cancelled = payment
        .cancel(Currency::Huf, started.transaction_id)
        .await
        .unwrap();

    println!("cancelled: {cancelled}");
    assert_eq!(cancelled["status"], "CANCELLED");

    let status = payment
        .status(Currency::Huf, order_ref.as_str())
        .await
        .unwrap();

    assert_eq!(status.status, PaymentStatus::Cancelled);
    assert!(status.end_state);

    // A transaction can be cancelled only once.
    assert_eq!(
        refused(payment.cancel(Currency::Huf, started.transaction_id).await),
        [ErrorCode::TRANSACTION_INVALID_STATE]
    );
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_payment_with_the_optional_fields_is_accepted(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();

    let address = || Address::new(NAME, "hu", "Budapest", "1111", "Address 1");

    let request = PaymentRequest::new(
        Currency::Huf,
        40,
        order_ref("rust-smoke-full"),
        EMAIL,
        "HU",
        BACK_URL,
    )
    .customer("v2 SimplePay Teszt")
    .invoice(address().state("Budapest").phone("06203164978"))
    .delivery(address())
    .items([
        Item::new("Product name 1", 5)
            .quantity(2)
            .reference("Product ID 1")
            .description("Product description 1")
            .tax(0),
        Item::new("Product name 2", 30),
    ])
    .shipping_cost(20)
    .discount(10)
    .two_step(false)
    .three_ds_req_auth_method("02");

    let started = payment.start(&request).await.unwrap();

    println!("started: {started:?}");

    payment
        .cancel(Currency::Huf, started.transaction_id)
        .await
        .unwrap();
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_card_registration_answers_with_its_recurring_tokens(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();

    let request = PaymentRequest::new(
        Currency::Huf,
        100,
        order_ref("rust-smoke-recurring"),
        EMAIL,
        "HU",
        BACK_URL,
    )
    .recurring(Recurring::new(3, "2030-12-01T18:00:00+02:00", 2000))
    .three_ds_req_auth_method("02");

    let started = payment.start(&request).await.unwrap();

    // The tokens are secrets of the card registration: print their number only.
    println!("tokens: {}", started.tokens.len());
    assert_eq!(started.tokens.len(), 3);
    assert!(started.tokens.iter().all(|token| token.starts_with("SPT")));

    payment
        .cancel(Currency::Huf, started.transaction_id)
        .await
        .unwrap();
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_fractional_amount_arrives_as_it_was_sent(app: Application) {
    let simplepay = simplepay(&app).await;

    if simplepay.config().merchant(Currency::Eur).is_err() {
        println!("skipped: no euro merchant account in the environment");
        return;
    }

    let payment = simplepay.payment();
    let order_ref = order_ref("rust-smoke-eur");
    let total: Decimal = "12.50".parse().unwrap();

    let started = payment
        .start(&PaymentRequest::new(
            Currency::Eur,
            total,
            order_ref.as_str(),
            EMAIL,
            "EN",
            BACK_URL,
        ))
        .await
        .unwrap();

    let queried = payment
        .query(Currency::Eur, order_ref.as_str())
        .await
        .unwrap();

    println!("queried: {queried:?}");
    assert_eq!(queried.total, total);
    assert_eq!(queried.currency, Currency::Eur);

    payment
        .cancel(Currency::Eur, started.transaction_id)
        .await
        .unwrap();
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_transaction_simplepay_does_not_know_is_reported(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();
    let unknown = order_ref("rust-smoke-unknown");

    assert_eq!(
        refused(payment.status(Currency::Huf, unknown.as_str()).await),
        [ErrorCode::TRANSACTION_NOT_FOUND]
    );

    let error = payment
        .query(Currency::Huf, unknown.as_str())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::TransactionNotFound), "{error:?}");
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn simplepay_signs_what_it_refuses(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();
    let cards = simplepay.card_storage();

    // A two-step payment nobody paid can't be finished.
    let order_ref_of_started = order_ref("rust-smoke-two-step");
    let started = payment
        .start(
            &PaymentRequest::new(
                Currency::Huf,
                100,
                order_ref_of_started.as_str(),
                EMAIL,
                "HU",
                BACK_URL,
            )
            .two_step(true),
        )
        .await
        .unwrap();

    assert_eq!(
        refused(
            payment
                .finish(&FinishRequest::new(
                    Currency::Huf,
                    started.transaction_id,
                    order_ref_of_started.as_str(),
                    100,
                    100,
                ))
                .await
        ),
        [ErrorCode::TRANSACTION_INVALID_STATE]
    );

    payment
        .cancel(Currency::Huf, started.transaction_id)
        .await
        .unwrap();

    // Neither the card nor the token below exists.
    let card_id = "000000000";
    let token = "SPT000000000000000000000000000000";

    refused(
        cards
            .do_payment(
                &CardStorageDoRequest::new(
                    Currency::Huf,
                    card_id,
                    order_ref("rust-smoke-do"),
                    100,
                    EMAIL,
                    BACK_URL,
                )
                .card_secret("not-a-card-secret"),
            )
            .await,
    );

    assert_eq!(
        refused(
            cards
                .do_recurring(&RecurringRequest::new(
                    Currency::Huf,
                    token,
                    order_ref("rust-smoke-dorecurring"),
                    100,
                    EMAIL,
                    BACK_URL,
                    TransactionType::Mit,
                ))
                .await
        ),
        [ErrorCode::RECURRING_TOKEN_NOT_FOUND]
    );

    assert_eq!(
        refused(cards.card_query(Currency::Huf, card_id, true).await),
        [ErrorCode::STORED_CARD_NOT_FOUND]
    );
    assert_eq!(
        refused(cards.card_cancel(Currency::Huf, card_id).await),
        [ErrorCode::STORED_CARD_NOT_FOUND]
    );
    assert_eq!(
        refused(cards.token_query(Currency::Huf, token).await),
        [ErrorCode::RECURRING_TOKEN_NOT_FOUND]
    );
    assert_eq!(
        refused(cards.token_cancel(Currency::Huf, token).await),
        [ErrorCode::RECURRING_TOKEN_NOT_FOUND]
    );
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn an_instant_payment_starts(app: Application) {
    let simplepay = simplepay(&app).await;
    let payment = simplepay.payment();

    let started = payment
        .start_eam(&EamStartRequest::new(
            Currency::Huf,
            100,
            order_ref("rust-smoke-eam"),
            EMAIL,
            BACK_URL,
        ))
        .await
        .unwrap();

    println!("started: {started}");
    assert!(started["eam"].is_string());

    let transaction_id = started["transactionId"].as_u64().unwrap();

    let status = payment.status(Currency::Huf, transaction_id).await.unwrap();

    println!("status: {status:?}");
    assert!(!status.end_state);

    // SimplePay's documentation lets an instant payment be cancelled while it is `INIT`. In the
    // sandbox a started instant payment is `INPAYMENT` at once and the cancellation is refused,
    // so the outcome is only shown.
    match payment.cancel(Currency::Huf, transaction_id).await {
        Ok(cancelled) => println!("cancelled: {cancelled}"),
        Err(Error::Api(error)) => println!("the cancellation was refused: {error}"),
        Err(error) => panic!("{error:?}"),
    }
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_request_to_pay_starts_is_read_and_is_reversed(app: Application) {
    let simplepay = simplepay(&app).await;
    let rtp = simplepay.rtp();
    let order_ref = order_ref("rust-smoke-rtp");

    let started = rtp
        .start(&RtpStartRequest::new(
            Currency::Huf,
            100,
            order_ref.as_str(),
            EMAIL,
            BACK_URL,
            NAME,
        ))
        .await
        .unwrap();

    println!("started: {started:?}");
    assert!(started.transaction_id > 0);
    assert!(started.timeout.is_none());

    let queried = rtp
        .query(Currency::Huf, &RtpQuery::order_ref(order_ref.as_str()))
        .await
        .unwrap();

    println!("queried: {queried}");
    assert_eq!(queried["totalCount"], 1);
    assert_eq!(
        queried["transactions"][0]["transactionId"],
        started.transaction_id
    );
    assert_eq!(queried["transactions"][0]["status"], "INIT");

    // Nobody paid the request, so it can't be refunded. SimplePay finds it by the order reference
    // and by the identifier.
    assert_eq!(
        refused(
            rtp.refund(&RtpRefundRequest::for_order(
                Currency::Huf,
                order_ref.as_str(),
                10,
                100
            ))
            .await
        ),
        [ErrorCode::TRANSACTION_INVALID_STATE]
    );
    assert_eq!(
        refused(
            rtp.refund(&RtpRefundRequest::new(
                Currency::Huf,
                started.transaction_id.to_string(),
                10,
                100
            ))
            .await
        ),
        [ErrorCode::TRANSACTION_INVALID_STATE]
    );

    rtp.reverse(Currency::Huf, RtpRef::OrderRef(order_ref.clone()))
        .await
        .unwrap();

    let queried = rtp
        .query(
            Currency::Huf,
            &RtpQuery::transaction(started.transaction_id.to_string()).detailed(true),
        )
        .await
        .unwrap();

    println!("queried after the reversal: {queried}");
    assert_eq!(queried["transactions"][0]["status"], "REVERSED");
}

#[laravel::test(app = create)]
#[ignore = "calls SimplePay's sandbox"]
async fn a_batch_of_requests_to_pay_is_sent_and_reversed(app: Application) {
    let simplepay = simplepay(&app).await;
    let rtp = simplepay.rtp();

    let sent = rtp
        .do_payments(&RtpDoRequest::new(
            Currency::Huf,
            [
                RtpPayment::new(order_ref("rust-smoke-rtp-a"), 100, EMAIL, NAME),
                RtpPayment::new(order_ref("rust-smoke-rtp-b"), 200, EMAIL, NAME),
            ],
        ))
        .await
        .unwrap();

    println!("sent: {sent}");

    // The package generated the reference of the batch.
    let package_ref = sent["packageRef"].as_str().unwrap();

    let queried = rtp
        .query(Currency::Huf, &RtpQuery::package(package_ref))
        .await
        .unwrap();

    println!("queried: {queried}");
    assert_eq!(queried["totalCount"], 2);

    for transaction in queried["transactions"].as_array().unwrap() {
        let transaction_id = transaction["transactionId"].as_u64().unwrap().to_string();

        rtp.reverse(Currency::Huf, RtpRef::Transaction(transaction_id))
            .await
            .unwrap();
    }
}
