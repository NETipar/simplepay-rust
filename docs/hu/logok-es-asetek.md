# Logók és assetek

A csomag hordozza a SimplePay kereskedői logócsomagját: a SimplePay-logókat, a kártya- és tárcalogókat, valamint ezek előre összeállított kombinációit. A SimplePay azt kéri a kereskedőktől, hogy a logóját ott jelenítsék meg, ahol a vásárló fizetési módot választ.

## Az assetek bekapcsolása

A képek az alkalmazásod binárisába ágyazódnak, amelyet nagyjából 5,5 MB-tal növelnek, ezért egy alapból kikapcsolt Cargo feature mögött vannak:

```toml
[dependencies]
netipar-simplepay = { git = "https://github.com/NETipar/simplepay-rust", features = ["assets"] }
```

A feature-rel a service provider a `/vendor/simplepay` alatt szolgálja ki a képeket. Publikálási lépés nincs.

## Címek

Az `url::vendor_asset` felépíti egy kép címét, és hozzáfűzi a fájl hash-ét, így a böngészők friss példányt kérnek, ha a fájl megváltozik:

```rust
use laravel::url;

/// Such as `https://example.com/vendor/simplepay/logos/simplepay_200x50.png?id=34b6aba934cd2bfe`.
pub fn logo() -> String {
    url::vendor_asset("simplepay", "logos/simplepay_200x50.png")
}
```

Sablonban:

```html
<img src="{{ vendor_asset("simplepay", "logos/simplepay_200x50.png") }}" alt="SimplePay" width="200" height="50">
```

React vagy Vue oldalon a sima útvonal is működik: `/vendor/simplepay/logos/simplepay_200x50.png`.

Egy kép lecseréléséhez tegyél azonos útvonalú fájlt az alkalmazásod `public/vendor/simplepay/` mappájába.

## A képek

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

A függőleges logó fehér változatának neve `simplepay_vertical-wite.png`, ahogy a SimplePay logócsomagjában.

## Előre összeállított kombinációk

Egy kombináció egyetlen képen mutatja a SimplePay-logót az elfogadott kártyák logóival, így nem neked kell elrendezned őket. Válaszd azt a mappát, amelyik megfelel annak, amit a kereskedői fiókod elfogad (American Expresszel vagy anélkül, qvikkel, OTP SZÉP-kártyával), aztán az elrendezést:

- `bankcards_logos_new.png`: csak a kártyalogók.
- `simplepay_bankcard_logos_left...png`: a SimplePay-logó a kártyalogóktól balra.
- `simplepay_bankcard_logos_top_horizontal...png`: a SimplePay-logó a kártyalogók fölött, széles elrendezésben.
- `simplepay_bankcard_logos_vertical...png` vagy `..._top_vertical...png`: magas elrendezés.

A `-hu` végű fájlok magyar szöveget tartalmaznak. Nem minden mappában van meg minden elrendezés.

```html
<img
    src="{{ vendor_asset("simplepay", "variaciok/SimplePay_Logo_wo_Amex/simplepay_bankcard_logos_left_new-hu.png") }}"
    alt="SimplePay: Visa, Mastercard, Maestro"
>
```

A pluszjelet tartalmazó mappanév a címben úgy is működik, ahogy van, és `%2B` alakban is.

## Egy fizetési oldal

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

## Eltérések a PHP-csomagtól

- A képeket a bináris szolgálja ki; a `php artisan vendor:publish --tag=simplepay-assets` parancsnak nincs megfelelője.
- A logócsomag tervezői forrásfájljai (`.psd`, `.ai`) nincsenek benne.
