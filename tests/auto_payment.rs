//! Payments with card data against a faked SimplePay API. The expected bodies follow the PHP
//! package's tests.

use laravel::http::client;
use laravel::testing::prelude::*;
use netipar_simplepay::{
    Address, AutoPaymentRequest, BrowserData, CardData, Currency, Item, SimplePay, SimplePayConfig,
    ThreeDsExternal, TransactionType,
};

mod common;

use common::{HUF_KEY, SDK_VERSION, accepted, configure, create, sent, signed};

fn request() -> AutoPaymentRequest {
    AutoPaymentRequest::new(
        Currency::Huf,
        100,
        "AUTO-1",
        "test@example.com",
        CardData::new("4908366099900425", "0130", "123").holder("Test Holder"),
        TransactionType::Cit,
    )
}

#[laravel::test(app = create)]
async fn an_auto_payment_goes_to_the_card_data_endpoint(app: Application) {
    let http = client::fake().with(
        "sandbox.simplepay.hu/pay/pay/auto/pspHU",
        signed(
            &json!({"transactionId": 123_456, "orderRef": "AUTO-1"}),
            HUF_KEY,
        ),
    );

    let simplepay = app.resolve::<SimplePay>().await;
    let response = simplepay
        .auto_payment()
        .auto(
            &request()
                .browser(BrowserData {
                    accept: "text/html".to_owned(),
                    agent: "Mozilla/5.0".to_owned(),
                    ip: None,
                    java_enabled: false,
                    language: "hu-HU".to_owned(),
                    color_depth: 24,
                    screen_height: 1080,
                    screen_width: 1920,
                    time_zone: -120,
                })
                .url("https://example.com/back")
                .three_ds_req_auth_method("02")
                .language("HU"),
        )
        .await
        .unwrap();

    assert_eq!(
        response,
        json!({"transactionId": 123_456, "orderRef": "AUTO-1"})
    );

    let (url, body) = sent(&http);

    assert_eq!(url, "https://sandbox.simplepay.hu/pay/pay/auto/pspHU");
    assert_eq!(
        body,
        json!({
            "merchant": "TEST_HUF_MERCHANT",
            "orderRef": "AUTO-1",
            "currency": "HUF",
            "total": 100.0,
            "customerEmail": "test@example.com",
            "cardData": {
                "number": "4908366099900425",
                "expiry": "0130",
                "cvc": "123",
                "holder": "Test Holder",
            },
            "type": "CIT",
            "browser": {
                "accept": "text/html",
                "agent": "Mozilla/5.0",
                "java": false,
                "lang": "hu-HU",
                "color": 24,
                "height": 1080,
                "width": 1920,
                "tz": -120,
            },
            "threeDSReqAuthMethod": "02",
            "url": "https://example.com/back",
            "language": "HU",
            "sdkVersion": SDK_VERSION,
        })
    );
}

#[laravel::test(app = create)]
async fn an_auto_payment_sends_the_addresses_and_the_items(app: Application) {
    let http = client::fake().with("*/pay/pay/auto/pspHU", accepted(HUF_KEY));

    let simplepay = app.resolve::<SimplePay>().await;
    simplepay
        .auto_payment()
        .auto(
            &request()
                .customer("Customer Name")
                .invoice(Address::new(
                    "Customer Kft.",
                    "hu",
                    "Budapest",
                    "1111",
                    "Main Street 1",
                ))
                .delivery(Address::new(
                    "Customer Name",
                    "hu",
                    "Debrecen",
                    "4024",
                    "Side Street 2",
                ))
                .items([Item::new("Product", 100)])
                .three_ds_external(ThreeDsExternal::new("01234567980123456789", "01", "ABCDEF"))
                .shipping_cost(20)
                .discount(10)
                .pocket("09"),
        )
        .await
        .unwrap();

    let (_, body) = sent(&http);

    assert_eq!(body["customer"], "Customer Name");
    assert_eq!(
        body["3DSecExternal"],
        json!({"xid": "01234567980123456789", "eci": "01", "cavv": "ABCDEF"})
    );
    assert_eq!(body["shippingCost"], 20.0);
    assert_eq!(body["discount"], 10.0);
    assert_eq!(body["pocket"], "09");
    assert_eq!(body["invoice"]["city"], "Budapest");
    assert_eq!(body["delivery"]["city"], "Debrecen");
    assert_eq!(
        body["items"],
        json!([{"title": "Product", "amount": 1, "price": 100.0}])
    );
}

#[laravel::test]
async fn the_live_system_has_its_own_card_data_host() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<SimplePayConfig>().sandbox = false;
        })
        .create();

    app.scope(async || {
        let http = client::fake().with("*", accepted(HUF_KEY));
        let simplepay = laravel::resolve::<SimplePay>().await.unwrap();

        simplepay.auto_payment().auto(&request()).await.unwrap();

        let (url, _) = sent(&http);
        assert_eq!(url, "https://securepay.simplepay.hu/pay/pay/auto/pspHU");
    })
    .await;
}

#[test]
fn debug_output_hides_the_card_data() {
    let debug = format!(
        "{:?}",
        request().three_ds_external(ThreeDsExternal::new(
            "the-3ds-identifier",
            "01",
            "the-3ds-cryptogram"
        ))
    );

    assert!(debug.contains("Test Holder"), "{debug}");
    assert!(!debug.contains("the-3ds-identifier"), "{debug}");
    assert!(!debug.contains("the-3ds-cryptogram"), "{debug}");
    assert!(!debug.contains("4908366099900425"), "{debug}");
    assert!(!debug.contains("0130"), "{debug}");
    assert!(!debug.contains("123"), "{debug}");
}
