# Logos and assets

The package carries SimplePay's merchant logo pack: the SimplePay logos, the card and wallet logos, and pre-composed combinations of them. SimplePay asks merchants to show its logo where the customer chooses to pay.

## Enabling the assets

The images are embedded in your application's binary, which they make about 5.5 MB larger, so they are behind a Cargo feature that is off by default:

```toml
[dependencies]
netipar-simplepay = { git = "https://github.com/NETipar/simplepay-rust", features = ["assets"] }
```

With the feature, the service provider serves the images under `/vendor/simplepay`. There is no publishing step.

## URLs

`url::vendor_asset` builds the URL of an image and appends a hash of the file, so browsers fetch a fresh copy when the file changes:

```rust
use laravel::url;

/// Such as `https://example.com/vendor/simplepay/logos/simplepay_200x50.png?id=34b6aba934cd2bfe`.
pub fn logo() -> String {
    url::vendor_asset("simplepay", "logos/simplepay_200x50.png")
}
```

In a template:

```html
<img src="{{ vendor_asset("simplepay", "logos/simplepay_200x50.png") }}" alt="SimplePay" width="200" height="50">
```

In a React or Vue page the plain path works too: `/vendor/simplepay/logos/simplepay_200x50.png`.

To replace an image, put a file with the same path under your application's `public/vendor/simplepay/`.

## The images

```text
/vendor/simplepay/
├── logos/                             Individual logos
│   ├── simplepay_200x50.png           SimplePay main logo (200x50)
│   ├── simplepay_w140.png             SimplePay, 140 px wide
│   ├── simplepay_w240.png             SimplePay, 240 px wide
│   ├── simplepay_w360.png             SimplePay, 360 px wide
│   ├── simplepay_horizontal_01.png    Horizontal logo, first version
│   ├── simplepay_horizontal_02.png    Horizontal logo, second version
│   ├── simplepay_vertical.png         Vertical logo
│   ├── simplepay_vertical.svg         Vertical logo (SVG)
│   ├── simplepay_top.png              Logo for the top of a page
│   ├── simplepay_*-white.png          White variants, for dark backgrounds
│   ├── visa_logo_color.png            Visa (colour)
│   ├── visa_logo_bw.png               Visa (black and white)
│   ├── mastercard_logo_color_new.png
│   ├── mastercard_logo_bw_new.png
│   ├── maestro_logo_color_new.png
│   ├── maestro_logo_bw_new.png
│   ├── amex_logo_color.png
│   ├── amex_logo_bw.png
│   ├── Apple_Pay_Mark_RGB.png
│   ├── GPay_logo_color_new.png
│   ├── qvik_logo_color.png
│   └── OTPszepkartya_logo_color.png
└── variaciok/                         Pre-composed combinations
    ├── SimplePay_Logo+MC-Maestro-Visa/
    ├── SimplePay_Logo+Qvik/
    ├── SimplePay_Logo+SZEP/
    ├── SimplePay_Logo_with_Amex/
    ├── SimplePay_Logo_with_Amex+Qvik/
    ├── SimplePay_Logo_wo_Amex/
    ├── SimplePay_Logo_wo_Amex+Qvik/
    ├── SimplePay_Logo_kartyak_wo_Amex/
    └── SimplePay_Logo-kartyak_with_Amex/
```

The white variant of the vertical logo is named `simplepay_vertical-wite.png`, as in SimplePay's logo pack.

## Pre-composed combinations

A combination shows the SimplePay logo with the logos of the accepted cards in one image, so you don't lay them out yourself. Choose the folder that matches what your merchant account accepts (with or without American Express, with qvik, with the OTP SZÉP card), then the layout:

- `bankcards_logos_new.png`: the card logos alone.
- `simplepay_bankcard_logos_left...png`: the SimplePay logo on the left of the card logos.
- `simplepay_bankcard_logos_top_horizontal...png`: the SimplePay logo above the card logos, in a wide layout.
- `simplepay_bankcard_logos_vertical...png` or `..._top_vertical...png`: a tall layout.

Files ending in `-hu` carry Hungarian text. Not every folder has every layout.

```html
<img
    src="{{ vendor_asset("simplepay", "variaciok/SimplePay_Logo_wo_Amex/simplepay_bankcard_logos_left_new-hu.png") }}"
    alt="SimplePay: Visa, Mastercard, Maestro"
>
```

A folder name with a plus sign works in a URL as it is, and as `%2B` too.

## A checkout page

```html
<section class="payment-methods">
    <h2>Payment</h2>

    <label>
        <input type="radio" name="payment" value="simplepay" checked>
        <img src="{{ vendor_asset("simplepay", "logos/simplepay_w140.png") }}" alt="SimplePay" width="140">
    </label>

    <p class="accepted-cards">
        <img src="{{ vendor_asset("simplepay", "logos/visa_logo_color.png") }}" alt="Visa" height="24">
        <img src="{{ vendor_asset("simplepay", "logos/mastercard_logo_color_new.png") }}" alt="Mastercard" height="24">
        <img src="{{ vendor_asset("simplepay", "logos/maestro_logo_color_new.png") }}" alt="Maestro" height="24">
        <img src="{{ vendor_asset("simplepay", "logos/Apple_Pay_Mark_RGB.png") }}" alt="Apple Pay" height="24">
        <img src="{{ vendor_asset("simplepay", "logos/GPay_logo_color_new.png") }}" alt="Google Pay" height="24">
    </p>
</section>
```

## Differences from the PHP package

- The images are served from the binary; `php artisan vendor:publish --tag=simplepay-assets` has no counterpart.
- The designers' source files (`.psd`, `.ai`) of the logo pack are not included.
