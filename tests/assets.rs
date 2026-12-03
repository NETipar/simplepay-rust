//! The logos the package serves with the `assets` feature.

use laravel::testing::prelude::*;

mod common;

use common::create;

#[cfg(feature = "assets")]
#[laravel::test(app = create)]
async fn the_logos_are_served_under_the_vendor_path(app: Application) {
    app.get("/vendor/simplepay/logos/simplepay_200x50.png")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    app.get("/vendor/simplepay/logos/simplepay_vertical.svg")
        .await
        .assert_ok()
        .assert_header("content-type", "image/svg+xml");

    app.get("/vendor/simplepay/logos/missing.png")
        .await
        .assert_not_found();
}

#[cfg(feature = "assets")]
#[laravel::test(app = create)]
async fn the_logo_variations_are_served_from_folders_with_a_plus_sign(app: Application) {
    app.get("/vendor/simplepay/variaciok/SimplePay_Logo+Qvik/bankcards_logos_new.png")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    app.get("/vendor/simplepay/variaciok/SimplePay_Logo%2BQvik/bankcards_logos_new.png")
        .await
        .assert_ok();
}

#[cfg(feature = "assets")]
#[laravel::test(app = create)]
async fn a_logo_url_carries_a_hash_of_the_file(app: Application) {
    let url = laravel::url::vendor_asset("simplepay", "logos/visa_logo_color.png");

    let (path, hash) = url.split_once("?id=").expect("a hash in the URL");

    assert!(
        path.ends_with("/vendor/simplepay/logos/visa_logo_color.png"),
        "{url}"
    );
    assert!(!hash.is_empty(), "{url}");

    let path = path.split_once("/vendor/").map(|(_, rest)| rest).unwrap();
    app.get(format!("/vendor/{path}?id={hash}"))
        .await
        .assert_ok();
}

#[cfg(not(feature = "assets"))]
#[laravel::test(app = create)]
async fn the_logos_are_not_served_without_the_feature(app: Application) {
    app.get("/vendor/simplepay/logos/simplepay_200x50.png")
        .await
        .assert_not_found();
}
