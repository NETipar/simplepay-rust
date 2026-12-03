# Release Notes

## [Unreleased](https://github.com/NETipar/simplepay-rust/compare/v0.1.0...HEAD)

## [v0.1.0](https://github.com/NETipar/simplepay-rust/compare/657e13e1027a896709baa89265f9e5950d55202f...v0.1.0) - 2026-12-03

### Added

- The first release: the Rust port of [`netipar/simplepay`](https://github.com/NETipar/simplepay) for Laravel Rust applications, following SimplePay's API v2.
- `SimplePayServiceProvider` reads a merchant account per currency (HUF, EUR, USD) from the environment variables of the PHP package and registers the `SimplePay` client.
- Payments: start, two-step finish, refund, query, status and cancel; instant payment, Apple Pay and merchant-side Google Pay.
- Card storage with OneClick and recurring tokens, card data on your own page, and Request to Pay.
- The IPN route (`POST /simplepay/ipn`) verifies SimplePay's signature and dispatches events; the back route (`GET /simplepay/back`) reads the customer's return.
- Requests are signed with HMAC-SHA384 and the signature of every response is verified; card data, tokens and bank account numbers are masked in the debug log.
- The `assets` feature serves SimplePay's logo pack under `/vendor/simplepay`.
- Guides in English and in Hungarian.
