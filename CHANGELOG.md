# Release Notes

## [Unreleased](https://github.com/NETipar/simplepay-rust/compare/v0.7.0...HEAD)

## [v0.7.0](https://github.com/NETipar/simplepay-rust/compare/v0.5.0...v0.7.0) - 2026-12-27

### Changed

- Requires `laravel-rust` 0.7. Cargo treats it as incompatible with 0.5 and 0.6, so an application on `laravel-rust` 0.7 could not register the provider of `netipar-simplepay` 0.5. The package's API did not change.
- Action: raise `netipar-simplepay` to `"0.7"` together with `laravel-rust`. An application that stays on `laravel-rust` 0.5 keeps `netipar-simplepay = "0.5"`. There is no crate version for `laravel-rust` 0.6: raise the framework to 0.7.

## [v0.5.0](https://github.com/NETipar/simplepay-rust/compare/v0.4.0...v0.5.0) - 2026-12-27

### Changed

- Requires `laravel-rust` 0.5. Cargo treats it as incompatible with 0.4, so an application on `laravel-rust` 0.5 could not register the provider of `netipar-simplepay` 0.4. The package's API did not change.
- Action: raise `netipar-simplepay` to `"0.5"` together with `laravel-rust`. An application that stays on `laravel-rust` 0.4 keeps `netipar-simplepay = "0.4"`.

## [v0.4.0](https://github.com/NETipar/simplepay-rust/compare/v0.2.0...v0.4.0) - 2026-12-27

### Added

- 39 error codes that SimplePay's developer portal and English documentation list, such as `2070` (card type not allowed) and `3307` (3DS version cannot be determined). `ErrorCode` knows 390 codes. Where SimplePay publishes no Hungarian text, the description is a translation of the English one.

### Changed

- Requires `laravel-rust` 0.4. Cargo treats it as incompatible with 0.2 and 0.3, so an application on `laravel-rust` 0.4 could not register the provider of `netipar-simplepay` 0.2. There is no crate version for `laravel-rust` 0.3.
- Action: raise `netipar-simplepay` to `"0.4"` together with `laravel-rust`. An application that stays on `laravel-rust` 0.2 keeps `netipar-simplepay = "0.2"`.
- Requires `serde_json` 1.0.157, which fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.

### Documentation

- The English and Hungarian error code guides list the new codes.

## [v0.2.0](https://github.com/NETipar/simplepay-rust/compare/v0.1.0...v0.2.0) - 2026-12-04

### Changed

- Requires `laravel-rust` 0.2. Cargo treats it as incompatible with 0.1, so an application on `laravel-rust` 0.2 could not register the provider of `netipar-simplepay` 0.1. The package's API did not change.
- Action: raise `netipar-simplepay` to `"0.2"` together with `laravel-rust`. An application that stays on `laravel-rust` 0.1 keeps `netipar-simplepay = "0.1"`.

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
