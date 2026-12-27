# Hibakódok

A csomag minden hívása `netipar_simplepay::Error` hibával tér vissza. Ez az útmutató megmutatja, hogyan kezeld, utána felsorolja a SimplePay API hibakódjait.

## A hiba

- `Error::Api`: a SimplePay hibakódokkal válaszolt. A hiba megőrzi a kódokat és a teljes választörzset.
- `Error::Http`: a SimplePay HTTP-hibastátusszal válaszolt.
- `Error::Transport`: a SimplePay nem volt elérhető, vagy nem válaszolt időben.
- `Error::InvalidSignature`: a SimplePay üzenetén nincs aláírás, vagy az aláírás nem egyezik az üzenettel.
- `Error::Json`: a válasz nem az a JSON, amelyet a csomag vár.
- `Error::Malformed`: egy bejövő üzenet nem megfelelő, például a back URL paramétere nem Base64.
- `Error::MerchantNotConfigured`, `Error::UnknownMerchant`: a pénznemhez vagy a kereskedőhöz nincs beállított kereskedői fiók.
- `Error::TransactionNotFound`: a lekérdezés nem talált tranzakciót.

Az enum később új változatokat kaphat, ezért a `match`-be kell egy mindent elkapó ág.

## API-hibák kezelése

```rust
use netipar_simplepay::{Error, ErrorCode};

fn describe(error: &Error) -> String {
    match error {
        Error::Api(api) if api.has(ErrorCode::INSUFFICIENT_FUNDS) => {
            "Nincs elég fedezet a kártyán.".to_owned()
        }
        // Az üzenet minden kódot felsorol a magyar leírásával.
        Error::Api(api) => format!("A SimplePay elutasította a kérést: {api}"),
        other => other.to_string(),
    }
}
```

Az `api.codes()` a kódokat adja abban a sorrendben, ahogy a SimplePay küldte, az `api.has(code)` megmondja, hogy egy kód köztük van-e, az `api.body()` pedig a teljes választörzs.

## 3DS challenge

Ha a kártyakibocsátó 3DS challenge-et kér, a SimplePay `3004`-es hibakóddal és egy `redirectUrl` címmel válaszol. Irányítsd oda a vásárlót; a challenge után a SimplePay a kérés `url` címére küldi vissza.

```rust
use netipar_simplepay::{Error, ErrorCode};

/// A 3DS challenge címe, ha a hiba az.
fn challenge_url(error: &Error) -> Option<&str> {
    match error {
        Error::Api(api) if api.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT) => {
            api.body()["redirectUrl"].as_str()
        }
        _ => None,
    }
}
```

A `do_google_pay` ezt elvégzi helyetted: hiba helyett a válaszban adja vissza a címet; lásd [Google Pay](google-pay.md).

## `ErrorCode`

Az `ErrorCode` egy kód számát csomagolja. A csomag által ismert kódok nevesített konstansok, mindegyik a SimplePay magyar leírásával; a még nem ismert kód is érvényes `ErrorCode`.

```rust
use netipar_simplepay::ErrorCode;

let code = ErrorCode::new(5083);

assert_eq!(code, ErrorCode::TOKEN_TIMES_REQUIRED);
assert_eq!(code.description(), Some("Token times szükséges"));
assert_eq!(code.to_string(), "[5083] Token times szükséges");
assert_eq!(ErrorCode::new(99999).description(), None);
```

## A kódok

A táblázatok minden kódot a konstansával és a magyar leírásával adnak meg.

### Általános hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 999 | `GENERAL_ERROR` | Általános hibakód |
| 1003 | `TRANSACTION_REJECTED` | Elutasított tranzakció |
| 1200 | `REQUEST_SIGNATURE_INVALID` | Érvénytelen aláírás |
| 1400 | `CARD_STORAGE_ERROR` | Kártyatárolási hiba |
| 1500 | `STORED_CARD_NOT_FOUND_2` | A tárolt kártya nem található |
| 1529 | `INTERNAL_ERROR` | SimplePay belső hiba |
| 1600 | `INVALID_EXTERNAL_ID` | Érvénytelen külső azonosító |
| 1650 | `TRANSACTION_EXISTS_NOT_RESTARTABLE` | A tranzakció már létezik (és nincs újraindíthatóként jelölve) |
| 1800 | `INVALID_STORED_CARD_AMOUNT` | Érvénytelen összeg tárolt kártyához |
| 1900 | `INTERNAL_ERROR_3` | Belső hiba |
| 2999 | `INTERNAL_ERROR_2` | SimplePay belső hiba |

### Fizetési és kártyahibák (2xxx)

| Kód | Konstans | Leírás |
|-----|------|--------|
| 2000 | `CURRENCY_NOT_VALID` | Érvénytelen devizanem |
| 2001 | `SIMPLE_APP_UNAVAILABLE` | A Simple alkalmazás átmenetileg nem érhető el |
| 2003 | `INVALID_PASSWORD` | Megadott jelszó érvénytelen |
| 2004 | `GENERAL_ERROR_2` | Általános hibakód |
| 2006 | `MERCHANT_NOT_FOUND` | Megadott kereskedő nem található |
| 2007 | `INVALID_CART_DATA` | Hibás kosáradatok |
| 2008 | `INVALID_EMAIL` | Megadott e-mail nem megfelelő |
| 2010 | `INVALID_TRANSACTION_ID` | Megadott tranzakcióazonosító nem megfelelő |
| 2013 | `INSUFFICIENT_FUNDS` | Nincs elég fedezet a kártyán |
| 2014 | `PASSWORD_REQUIRED` | Fizetéshez jelszó szükséges |
| 2016 | `PAYMENT_CANCELLED_BY_USER` | A felhasználó megszakította a fizetést |
| 2019 | `ACQUIRER_TIMEOUT` | Időtúllépés az elfogadói kommunikációban |
| 2020 | `ACQUIRER_ERROR` | Elfogadó bank oldali hiba |
| 2021 | `INTERACTIVE_3DS_REQUIRED` | Kártyakibocsátó interaktív 3DS ellenőrzést igényel |
| 2022 | `REFUND_BEFORE_AUTHORIZATION` | A visszatérítési kérés az autorizáció lezárása előtt érkezett |
| 2023 | `REPEATED_3DS_FAILED` | A megismételt 3DS ellenőrzés is sikertelen |
| 2030 | `CARD_NOT_DELETABLE_OR_INVALID_AMOUNT` | Kártya nem törölhető, mert egyenlege pozitív / Megadott összeg helytelen |
| 2040 | `INVALID_CURRENCY` | Érvénytelen devizanem |
| 2063 | `CARD_INACTIVE` | Kártya inaktív |
| 2064 | `INVALID_CARD_DATA` | Hibás bankkártya adatok |
| 2065 | `CARD_REVOCATION_REQUIRED` | A megadott kártya bevonása szükséges / nem létező kártya |
| 2066 | `CARD_NOT_CHARGEABLE_OR_LIMIT_EXCEEDED` | Kártya nem terhelhető / limittúllépés miatt |
| 2068 | `CARD_DATA_ERROR_OR_NOT_EXIST` | Kártya adat hiba / nem létező kártya |
| 2070 | `CARD_TYPE_NOT_ALLOWED` | Nem engedélyezett vagy nem felismerhető kártyatípus |
| 2071 | `INVALID_CARD_DATA_OR_NOT_EXIST` | Hibás bankkártya adatok / nem létező kártya |
| 2072 | `INVALID_CARD_DATA_CHECK_REQUIRED` | Hibásan megadott bankkártya adatok, ellenőrzés szükséges |
| 2073 | `INVALID_CARD_DATA_CHECK_REQUIRED_2` | Hibásan megadott bankkártya adatok, ellenőrzés szükséges |
| 2074 | `CARDHOLDER_NAME_TOO_LONG` | Kártyabirtokos neve több, mint 32 karakter |
| 2077 | `INVALID_CVC` | Érvénytelen CVC |
| 2078 | `GENERAL_CARD_ERROR` | Általános hiba, a kártyakibocsátó bank nem adja meg a hiba okát |
| 2079 | `ACQUIRER_NOT_AVAILABLE` | A routingnak megfelelő elfogadó bank nem érhető el |
| 2121 | `INVALID_RECURRING_AMOUNT` | Érvénytelen ismétlődő összeg |
| 2130 | `INVALID_INPUT_CODE` | Helytelen bemeneti kód |
| 2131 | `INVALID_ADDRESS` | Helytelen cím megadás |
| 2132 | `INVALID_BIRTH_DATE` | Helytelen születési dátum |

### 3DS hibák (3xxx)

| Kód | Konstans | Leírás |
|-----|------|--------|
| 3000 | `GENERAL_3DS_ERROR` | Általános 3DS hiba |
| 3001 | `INVALID_3DS_RESPONSE` | Érvénytelen 3DS válaszüzenet |
| 3002 | `THREE_DS_PROCESS_ERROR` | 3DS folyamat hiba |
| 3003 | `THREE_DS_PROCESS_ERROR_2` | 3DS folyamat hiba |
| 3004 | `THREE_DS_CHALLENGE_REDIRECT` | Redirect 3DS challenge folyamán |
| 3005 | `THREE_DS_INTERACTIVE_AUTH_REQUIRED` | 3DS interaktív azonosítás szükséges |
| 3006 | `THREE_DS_CARD_ASSOCIATION_TIMEOUT` | 3DS folyamat hiba - Kártyatársasági válasz nem, vagy késve érkezik meg |
| 3012 | `THREE_DS_NOT_CAPABLE_CARD` | 3DS folyamat hiba, nem 3DS képes kártya |
| 3013 | `THREE_DS_PROCESS_ERROR_3` | 3DS folyamat hiba |
| 3101 | `INVALID_3DS_ISSUER_RESPONSE` | Érvénytelen 3DS válaszüzenet a kibocsátó banktól |
| 3102 | `INVALID_3DS_VERSION` | Érvénytelen 3DS verzió |
| 3103 | `THREE_DS_TEMPORARY_OUTAGE` | Átmeneti kiesés a 3DS ellenőrzés során |
| 3201 | `THREE_DS_DATA_MISSING` | Hiányos 3DS adatok |
| 3202 | `THREE_DS_DATA_ERROR` | Hibás 3DS adatok |
| 3203 | `THREE_DS_DATA_FORMAT_ERROR` | 3DS adat formátum hiba, vagy szükséges adat hiánya |
| 3204 | `THREE_DS_DUPLICATE_DATA` | Duplikált 3DS adatok |
| 3301 | `THREE_DS_DUPLICATE_ID` | Duplikált 3DS azonosító |
| 3302 | `THREE_DS_ENCRYPTION_ERROR` | Hibás titkosítású 3DS adatok |
| 3303 | `THREE_DS_INTERNAL_ERROR` | 3DS belső hiba, érvénytelen 3DS végpont |
| 3304 | `THREE_DS_INVALID_ISO_CODE` | Nem megfelelő ISO kód a 3DS adatokban |
| 3305 | `THREE_DS_INVALID_TRANSACTION_DATA` | Nem megfelelő tranzakciós adatok a 3DS ellenőrzés során |
| 3306 | `THREE_DS_INVALID_MCC` | Az egyedi VPOS-nál beállított MCC kód érvénytelen |
| 3307 | `THREE_DS_VERSION_UNDETERMINED` | A kártyával kompatibilis 3DS verzió nem állapítható meg |
| 3402 | `THREE_DS_VERIFICATION_TIMEOUT` | 3DS ellenőrzési folyamat időtúllépés |
| 3403 | `THREE_DS_TEMPORARY_ERROR` | 3DS átmeneti rendszerhiba |
| 3404 | `THREE_DS_PERMANENT_ERROR` | 3DS tartósan fennálló rendszerhiba |
| 3405 | `THREE_DS_SYSTEM_ERROR` | 3DS rendszerhiba |
| 3500 | `THREE_DS_ACS_GENERAL_ERROR` | 3DS ACS általános hiba, kártyakibocsátó bank oldal |
| 3501 | `THREE_DS_ACS_CANCELLED_BY_USER` | 3DS ACS - a felhasználó megszakította az interaktív azonosítást |
| 3504 | `THREE_DS_ACS_TIMEOUT` | 3DS ACS timeout, kártyakibocsátó bank oldal |
| 3505 | `THREE_DS_ACS_NO_RESPONSE` | 3DS ACS timeout, kártyakibocsátó bank oldalról nem érkezik válasz |
| 3506 | `THREE_DS_ACS_TRANSACTION_ERROR` | 3DS ACS tranzakció hiba, kártyakibocsátó bank oldali |
| 3507 | `THREE_DS_ACS_UNKNOWN_ERROR` | 3DS ACS ismeretlen hiba, kártyakibocsátó bank oldal |
| 3508 | `THREE_DS_ACS_COMPONENT_ERROR` | 3DS ACS tranzakció hiba, kártyakibocsátó bank oldali komponensben |
| 3911 | `THREE_DS_DATA_ERROR_2` | Hibás 3DS adatok |
| 3912 | `THREE_DS_DATA_ERROR_3` | Hibás 3DS adatok |

### API hibák (5xxx)

#### Általános API hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5000 | `API_GENERAL_ERROR` | Általános hibakód |
| 5010 | `MERCHANT_ACCOUNT_NOT_FOUND` | A kereskedői fiók nem található |
| 5011 | `TRANSACTION_NOT_FOUND` | A tranzakció nem található |
| 5012 | `MERCHANT_ACCOUNT_MISMATCH` | A kereskedői fiók nem egyezik meg |
| 5013 | `TRANSACTION_ALREADY_EXISTS` | A tranzakció már létezik |
| 5014 | `INVALID_TRANSACTION_TYPE` | A tranzakció nem megfelelő típusú |
| 5015 | `TRANSACTION_IN_PAYMENT` | A tranzakció éppen fizetés alatt |
| 5016 | `TRANSACTION_TIMEOUT` | Tranzakció időtúllépés |
| 5017 | `TRANSACTION_ABORTED` | A tranzakció meg lett szakítva |
| 5018 | `TRANSACTION_ALREADY_PAID` | A tranzakció már kifizetésre került |
| 5019 | `INVALID_TRANSACTION_IDENTIFIER` | Érvénytelen tranzakcióazonosító |
| 5020 | `ORIGINAL_TOTAL_CHECK_FAILED` | Az eredeti tranzakcióösszeg ellenőrzése sikertelen |
| 5021 | `TRANSACTION_ALREADY_FINISHED` | A tranzakció már lezárásra került |
| 5022 | `TRANSACTION_INVALID_STATE` | A tranzakció nem a kéréshez elvárt állapotban van |
| 5023 | `UNKNOWN_CURRENCY` | Ismeretlen / nem megfelelő fiók devizanem |
| 5024 | `INVALID_EMAIL_ADDRESS` | Érvénytelen e-mail cím |
| 5025 | `INVALID_NAME` | Érvénytelen név |
| 5026 | `TRANSACTION_BLOCKED_BY_FRAUD` | Tranzakció letiltva (sikertelen fraud-vizsgálat) |
| 5027 | `TRANSACTION_LOCK_ERROR` | Tranzakció zárolási probléma |
| 5028 | `TRANSACTION_NOT_RECONCILED` | A tranzakció nem egyeztetett |
| 5029 | `TRANSACTION_NOT_REFUNDED` | A tranzakció még nem került visszatérítésre |
| 5030 | `OPERATION_NOT_ALLOWED` | A művelet nem engedélyezett |
| 5033 | `REFUND_CANCEL_NOT_ALLOWED` | Visszatérítési tranzakció törlése nem engedélyezett |

#### Tárolt kártya és recurring hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5040 | `STORED_CARD_NOT_FOUND` | Tárolt kártya nem található |
| 5041 | `STORED_CARD_EXPIRED` | Tárolt kártya lejárt |
| 5042 | `STORED_CARD_DEACTIVATED` | Tárolt kártya inaktiválva |
| 5043 | `PHANTOM_STORED_CARD` | Fantom tárolt kártya |
| 5044 | `RECURRING_NOT_ENABLED` | Recurring nincs engedélyezve |
| 5045 | `RECURRING_REMOTE_ID_REQUIRED` | Ismétlődő regisztrációhoz távoli azonosító szükséges |
| 5046 | `RECURRING_IDTS_REQUIRED` | Ismétlődő regisztrációhoz IDTS szükséges |
| 5047 | `RECURRING_DUPLICATE_IDTS` | Ismétlődő IDTS |
| 5048 | `RECURRING_UNTIL_REQUIRED` | Recurring until szükséges |
| 5049 | `RECURRING_UNTIL_MISMATCH` | Recurring until eltér |
| 5071 | `STORED_CARD_INVALID_LENGTH` | Tárolt kártya érvénytelen hossz |
| 5072 | `STORED_CARD_INVALID_OPERATION` | Tárolt kártya érvénytelen művelet |
| 5080 | `ORIGINAL_ID_MISMATCH_ON_RECURRING` | Eredeti azonosító eltérés az ismétlődő regisztrációnál |
| 5081 | `RECURRING_TOKEN_NOT_FOUND` | Recurring token nem található |
| 5082 | `RECURRING_TOKEN_IN_USE` | Recurring token használatban |
| 5083 | `TOKEN_TIMES_REQUIRED` | Token times szükséges |
| 5084 | `TOKEN_TIMES_TOO_LARGE` | Token times túl nagy |
| 5085 | `TOKEN_UNTIL_REQUIRED` | Token until szükséges |
| 5086 | `TOKEN_UNTIL_TOO_LARGE` | Token until túl nagy |
| 5087 | `TOKEN_MAX_AMOUNT_REQUIRED` | Token maxAmount szükséges |
| 5088 | `TOKEN_MAX_AMOUNT_TOO_LARGE` | Token maxAmount túl nagy |
| 5089 | `RECURRING_AND_ONECLICK_CONFLICT` | Recurring és oneclick regisztráció egyszerre nem indítható |
| 5090 | `RECURRING_TOKEN_REQUIRED` | Recurring token szükséges |
| 5091 | `RECURRING_TOKEN_INACTIVE` | Recurring token inaktív |
| 5092 | `RECURRING_TOKEN_EXPIRED` | Recurring token lejárt |
| 5093 | `RECURRING_ACCOUNT_MISMATCH` | Recurring account eltérés |
| 5094 | `INVALID_TIMEOUT_DEFINITION` | Érvénytelen időtúllépés meghatározás |
| 5095 | `PRESELECTED_METHOD_REQUIRED` | Előre kiválasztott fizetési mód szükséges |
| 5096 | `EAM_NOT_ENABLED` | Az EAM használata nem engedélyezett |
| 5097 | `INVALID_EAM_TYPE` | Érvénytelen EAM típus |

#### Validációs hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5050 | `INVALID_PAYMENT_METHOD` | Érvénytelen fizetési módszer |
| 5051 | `INVALID_REFERENCE_NUMBER` | Érvénytelen referencia szám |
| 5052 | `INVALID_EXTERNAL_REFERENCE` | Érvénytelen külső referencia |
| 5053 | `INVALID_TIMESTAMP` | Érvénytelen időbélyeg |
| 5054 | `INVALID_BILLING_FIRST_NAME` | Érvénytelen számlázási keresztnév |
| 5055 | `INVALID_BILLING_LAST_NAME` | Érvénytelen számlázási vezetéknév |
| 5056 | `INVALID_BILLING_EMAIL` | Érvénytelen számlázási e-mail cím |
| 5057 | `INVALID_BILLING_PHONE` | Érvénytelen számlázási telefonszám |
| 5058 | `INVALID_BILLING_ADDRESS` | Érvénytelen számlázási cím |
| 5059 | `INVALID_BILLING_CITY` | Érvénytelen számlázási város |
| 5060 | `INVALID_SHIPPING_FIRST_NAME` | Érvénytelen szállítási keresztnév |
| 5061 | `INVALID_SHIPPING_LAST_NAME` | Érvénytelen szállítási vezetéknév |
| 5062 | `INVALID_SHIPPING_PHONE` | Érvénytelen szállítási telefonszám |
| 5063 | `INVALID_SHIPPING_ADDRESS` | Érvénytelen szállítási cím |
| 5064 | `INVALID_SHIPPING_CITY` | Érvénytelen szállítási város |
| 5065 | `INVALID_AMOUNT` | Érvénytelen összeg |
| 5066 | `INVALID_CURRENCY_CODE` | Érvénytelen pénznem |
| 5067 | `MISSING_BILLING_EMAIL` | Kötelező számlázási e-mail cím hiányzik |
| 5068 | `INVALID_SHIPPING_EMAIL` | Érvénytelen szállítási e-mail cím |
| 5069 | `MAX_AMOUNT_EXCEEDED` | Elérte a maximálisan megengedett összeget |
| 5070 | `DIRECT_PAYMENT_CREATION_ERROR` | Hiba az új közvetlen fizetés létrehozásakor |

#### Aláírás és kérés hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5100 | `INVALID_SIGNATURE` | Érvénytelen aláírás |
| 5101 | `MISSING_ORDER_REF` | Hiányzó rendelési hivatkozás |
| 5102 | `MISSING_ORDER_AMOUNT` | Hiányzó rendelési összeg |
| 5103 | `MISSING_ORDER_CURRENCY` | Hiányzó rendelési pénznem |
| 5104 | `MISSING_DATE` | Hiányzó dátum |
| 5105 | `CONFIRMATION_ERROR` | Hiba a megerősítés során |
| 5106 | `INVALID_REFUND_AMOUNT` | Érvénytelen visszatérítési összeg |
| 5110 | `INVALID_REFUND_TOTAL` | Nem megfelelő visszatérítendő összeg |
| 5111 | `ORDER_REF_OR_TRANSACTION_ID_REQUIRED` | Az orderRef és a transactionId közül az egyik küldése kötelező |
| 5113 | `SDK_VERSION_REQUIRED` | Az sdkVersion kötelező |
| 5150 | `MISSING_IOS_MERCHANT_ID` | Hiányzó iOS kereskedő azonosító |
| 5151 | `MISSING_EXTERNAL_REFERENCE` | Hiányzó külső referencia |
| 5199 | `INVALID_CARD_DETAILS` | Érvénytelen kártyaadatok |

#### Számla és termék hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5200 | `INVALID_INVOICE` | Érvénytelen számla |
| 5201 | `MISSING_MERCHANT_ID` | A kereskedői fiók azonosítója hiányzik |
| 5202 | `ACCESS_DENIED` | Hozzáférés megtagadva |
| 5203 | `INVALID_DATA` | Érvénytelen adat |
| 5204 | `INVALID_PRODUCT_CODE` | Érvénytelen termékkód |
| 5205 | `INVALID_PRODUCT_NAME` | Érvénytelen terméknév |
| 5206 | `INVALID_PRODUCT_INFO` | Érvénytelen termékinformáció |
| 5207 | `INVALID_PRODUCT_PRICE` | Érvénytelen termékár |
| 5208 | `INVALID_VAT_VALUE` | Érvénytelen ÁFA érték |
| 5209 | `INVALID_QUANTITY` | Érvénytelen mennyiség |
| 5210 | `INVALID_PRODUCT_VARIANT` | Érvénytelen termékváltozat |
| 5211 | `INVALID_PRODUCT_GROUP` | Érvénytelen termékcsoport |
| 5212 | `INVALID_PRICE` | Érvénytelen ár |
| 5213 | `MISSING_ORDER_REF_FIELD` | A kereskedői tranzakcióazonosító hiányzik |
| 5214 | `INVALID_DATE` | Érvénytelen dátum |
| 5215 | `INVALID_DISCOUNT` | Érvénytelen kedvezmény |
| 5216 | `INVALID_SHIPPING_AMOUNT` | Érvénytelen szállítási összeg |
| 5217 | `INVALID_METHOD` | Érvénytelen módszer |
| 5218 | `INVALID_REDIRECT_URL` | Érvénytelen visszairányítási URL |
| 5219 | `MISSING_OR_INVALID_CUSTOMER_EMAIL` | Email cím hiányzik, vagy nem email formátumú |
| 5220 | `INVALID_LANGUAGE` | A tranzakció nyelve nem megfelelő |
| 5221 | `INVALID_DISCOUNT_FORMAT` | Érvénytelen kedvezmény formátum |
| 5222 | `INVALID_SHIPPING_FORMAT` | Érvénytelen szállítási formátum |
| 5223 | `INVALID_OR_MISSING_CURRENCY` | A tranzakció pénzneme nem megfelelő, vagy hiányzik |
| 5224 | `INVALID_TIME_LIMIT` | Érvénytelen időkorlát |
| 5225 | `INVALID_WIRE_TRANSFER_TIME_LIMIT` | Érvénytelen banki átutalási időkorlát |
| 5226 | `INVALID_COMMUNICATION_STATE` | Érvénytelen kommunikációs állapot |
| 5227 | `INVALID_TIMEOUT_SPEC` | Érvénytelen időtúllépés meghatározás |
| 5228 | `REFUND_LIMIT_EXCEEDED` | Visszatérítési limit túllépve |
| 5229 | `REFUND_DEADLINE_EXPIRED` | Visszatérítési határidő lejárt |
| 5230 | `REFUND_NOT_ALLOWED` | Visszatérítés nem engedélyezett |

#### Tranzakciókezelési hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5301 | `USER_REDIRECT_REQUIRED` | Felhasználó átirányítása szükséges |
| 5302 | `INVALID_REQUEST_SIGNATURE` | Nem megfelelő aláírás a beérkező kérésben |
| 5303 | `INVALID_REQUEST_SIGNATURE_2` | Nem megfelelő aláírás a beérkező kérésben |
| 5304 | `TIMEOUT_FAILED_CALL` | Időtúllépés miatt sikertelen hívás |
| 5305 | `FAILED_TRANSACTION_SEND` | Sikertelen tranzakcióküldés az elfogadó felé |
| 5306 | `FAILED_TRANSACTION_CREATION` | Sikertelen tranzakciólétrehozás |
| 5307 | `CURRENCY_MISMATCH` | A kérésben megadott devizanem nem egyezik a fiókhoz beállítottal |
| 5308 | `TWO_STEP_NOT_ENABLED` | A kétlépcsős tranzakcióindítás nem engedélyezett a kereskedői fiókon |
| 5309 | `MISSING_INVOICE_NAME` | Számlázási adatokban a címzett hiányzik |
| 5310 | `MISSING_INVOICE_CITY` | Számlázási adatokban a város kötelező |
| 5311 | `MISSING_INVOICE_ZIP` | Számlázási adatokban az irányítószám kötelező |
| 5312 | `MISSING_INVOICE_ADDRESS` | Számlázási adatokban a cím első sora kötelező |
| 5313 | `MISSING_ITEM_TITLE` | A termék neve kötelező |
| 5314 | `MISSING_ITEM_PRICE` | A termék egységára kötelező |
| 5315 | `MISSING_ITEM_QUANTITY` | A rendelt mennyiség kötelező |
| 5316 | `MISSING_SHIPPING_NAME` | Szállítási adatokban a címzett kötelező |
| 5317 | `MISSING_SHIPPING_CITY` | Szállítási adatokban a város kötelező |
| 5318 | `MISSING_SHIPPING_ZIP` | Szállítási adatokban az irányítószám kötelező |
| 5319 | `MISSING_SHIPPING_ADDRESS` | Szállítási adatokban a cím első sora kötelező |
| 5320 | `MISSING_SDK_VERSION` | Az sdkVersion kötelező |
| 5321 | `INVALID_JSON_FORMAT` | Formátumhiba / érvénytelen JSON string |
| 5322 | `INVALID_COUNTRY` | Érvénytelen ország |
| 5323 | `INVALID_FINISH_AMOUNT` | Lezárás összege érvénytelen |
| 5324 | `ITEMS_OR_TOTAL_REQUIRED` | Termékek listája vagy tranzakcióföösszeg szükséges |
| 5325 | `INVALID_URL` | Érvénytelen URL |
| 5326 | `MISSING_CARD_ID` | Hiányzó cardId |
| 5327 | `MAX_ORDER_REFS_EXCEEDED` | Lekérdezendő orderRef-ek maximális számának túllépése |
| 5328 | `MAX_TRANSACTION_IDS_EXCEEDED` | Lekérdezendő tranzakcióazonosítók maximális számának túllépése |
| 5329 | `QUERY_FROM_AFTER_UNTIL` | Lekérdezésben a from az until időpontot meg kell előzze |
| 5330 | `QUERY_FROM_AND_UNTIL_REQUIRED` | Lekérdezésben from és until együttesen adandó meg |
| 5331 | `INVALID_TRANSACTION_SOURCE` | Érvénytelen tranzakció forrás |
| 5332 | `TRANSACTION_ID_AND_TARGET_REQUIRED` | Tranzakcióazonosító és célpont szükséges |
| 5333 | `MISSING_TRANSACTION_ID` | Hiányzó tranzakcióazonosító |
| 5334 | `CARD_DATA_REQUIRED` | Bankkártya adatok szükségesek |
| 5335 | `CARD_BIN_REQUIRED` | Bankkártya BIN szükséges |
| 5336 | `ANTI_FRAUD_HASH_REQUIRED` | Csalásellenes hash szükséges |
| 5337 | `DATA_SERIALIZATION_ERROR` | Hiba összetett adat szöveges formába írásakor |
| 5338 | `ACQUIRER_TRANSACTION_ID_REQUIRED` | Acquirer tranzakcióazonosítója szükséges |
| 5339 | `QUERY_DATE_OR_IDS_REQUIRED` | Lekérdezéshez az indítás időszaka vagy azonosítók szükségesek |
| 5340 | `TRANSACTION_NOT_WALLET_BOUND` | A tranzakció nem tárcához kötött |
| 5341 | `PARTNER_OPTION_REQUIRED` | Partner opció szükséges |
| 5342 | `PARTNER_ACCOUNTS_REQUIRED` | Partner számlák szükségesek |
| 5343 | `INVALID_TRANSACTION_STATUS` | Nem megfelelő tranzakcióstátusz |
| 5344 | `INVALID_TRANSACTION_STATUS_2` | Nem megfelelő tranzakcióstátusz |
| 5345 | `VAT_AMOUNT_BELOW_ZERO` | ÁFA összege kisebb, mint 0 |
| 5346 | `INVALID_TRANSACTION_MODE` | Érvénytelen tranzakciós mód |
| 5347 | `INVALID_INSTALLMENT_PLAN` | Érvénytelen részletfizetés |
| 5348 | `JWT_REQUIRED` | JWT szükséges |
| 5349 | `TRANSACTION_NOT_ALLOWED_ON_ACCOUNT` | A tranzakció nem engedélyezett az elszámoló fiókon |
| 5350 | `INVALID_EMAIL_FORMAT` | Érvénytelen email |
| 5351 | `INVALID_DAY` | Érvénytelen nap |
| 5352 | `SIMPLE_BUSINESS_ACCOUNT_ERROR` | Simple business fiók hiba / nem létező fiók |
| 5353 | `INVALID_START_END_PARAMS` | Érvénytelen kezdő és záró paraméterek |
| 5354 | `INVALID_DEVICE_ID` | Érvénytelen eszközazonosító |
| 5355 | `NOT_SOFT_POS_ACCOUNT` | Nem SoftPOS számla |
| 5356 | `INVALID_TEMPLATE` | Érvénytelen sablon |
| 5357 | `INVALID_ORDER_REF_FORMAT` | Érvénytelen rendelési hivatkozás |
| 5358 | `INVALID_PERIOD` | Érvénytelen időszak |
| 5359 | `SOFT_POS_NOT_AVAILABLE` | SoftPOS nem elérhető |
| 5360 | `REMOTE_ASSIGNMENT_FAILED` | A tranzakció távoli hozzárendelése sikertelen |
| 5361 | `REMOTE_DELETION_FAILED` | A tranzakció távoli törlése sikertelen |
| 5362 | `REMOTE_EXPIRATION_FAILED` | A tranzakció távoli lejáratának beállítása sikertelen |
| 5363 | `ORIGINAL_TRANSACTION_REQUIRED` | Eredeti tranzakció szükséges |
| 5364 | `INVALID_ADDITIONAL_INFO` | Érvénytelen további információ |
| 5365 | `PARTNER_ID_REQUIRED` | Partner azonosító megadása kötelező |
| 5366 | `INVALID_EAM_STATUS` | Érvénytelen EAM állapot |
| 5367 | `PAYMENT_REFERENCE_REQUIRED` | Fizetési hivatkozás megadása kötelező |
| 5368 | `DEBTOR_BIC_REQUIRED` | Adós bankjának BIC kódja szükséges |
| 5369 | `END_TO_END_ID_REQUIRED` | End-to-end azonosító megadása kötelező |
| 5370 | `INVALID_ITEM_PRICE` | Érvénytelen termékár |
| 5371 | `INVALID_ITEM_QUANTITY` | Érvénytelen termékmennyiség |
| 5372 | `AMOUNT_PAID_TO_MERCHANT` | Összeg kifizetve a kereskedőnek |
| 5373 | `APPLE_PAY_NOT_ENABLED` | Apple Pay nem engedélyezett |
| 5380 | `EMAIL_PARAMS_REQUIRED` | E-mail paraméterek szükségesek |
| 5381 | `EMAIL_TYPE_REQUIRED` | E-mail típus szükséges |
| 5382 | `CUSTOMER_EMAIL_REQUIRED` | Ügyfél e-mail címe szükséges |

#### Biztonsági és munkamenet hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5401 | `INVALID_SALT_LENGTH` | Érvénytelen salt, nem 32-64 hosszú |
| 5402 | `TRANSACTION_BASE_REQUIRED` | Tranzakció alapja szükséges |
| 5403 | `SIMPLE_TRANSACTION_IN_PAYMENT` | Simple tranzakció a fizetés alatt |
| 5404 | `INVALID_TRANSACTION_STATE` | Érvénytelen tranzakció állapot |
| 5405 | `TRANSACTION_NOT_IN_CDE_SESSION` | A tranzakció nem CDE munkamenetben van |
| 5413 | `WIRE_TRANSACTION_CREATED` | Létrejött utalási tranzakció |

#### Böngésző adatok (3DS)

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5501 | `BROWSER_ACCEPT_REQUIRED` | Böngésző accept kötelező |
| 5502 | `BROWSER_AGENT_REQUIRED` | Böngésző agent kötelező |
| 5503 | `BROWSER_IP_REQUIRED` | Böngésző ip kötelező |
| 5504 | `BROWSER_JAVA_REQUIRED` | Böngésző java kötelező |
| 5505 | `BROWSER_LANGUAGE_REQUIRED` | Böngésző nyelv kötelező |
| 5506 | `BROWSER_COLOR_REQUIRED` | Böngésző szín kötelező |
| 5507 | `BROWSER_HEIGHT_REQUIRED` | Böngésző magasság kötelező |
| 5508 | `BROWSER_WIDTH_REQUIRED` | Böngésző szélesség kötelező |
| 5509 | `BROWSER_TZ_REQUIRED` | Böngésző tz kötelező |
| 5511 | `INVALID_BROWSER_ACCEPT` | Érvénytelen böngésző accept |
| 5512 | `INVALID_BROWSER_AGENT` | Érvénytelen böngésző agent |
| 5513 | `INVALID_BROWSER_IP` | Érvénytelen böngésző IP-cím |
| 5514 | `INVALID_BROWSER_JAVA` | Érvénytelen böngésző java |
| 5515 | `INVALID_BROWSER_LANGUAGE` | Érvénytelen böngésző nyelv |
| 5516 | `INVALID_BROWSER_COLOR` | Érvénytelen böngésző szín |
| 5517 | `INVALID_BROWSER_HEIGHT` | Érvénytelen böngésző magasság |
| 5518 | `INVALID_BROWSER_WIDTH` | Érvénytelen böngésző szélesség |
| 5519 | `INVALID_BROWSER_TZ` | Érvénytelen böngésző tz |
| 5530 | `INVALID_TYPE` | Érvénytelen type |
| 5555 | `RAVEN_CALL_ERROR` | Hiba a Raven hívás során |

#### SoftPOS és eszköz hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5601 | `INVALID_IDENTIFICATION_CODE` | Érvénytelen azonosító kód |
| 5602 | `INVALID_MESSAGE` | Érvénytelen üzenet |
| 5603 | `INVALID_TRANSACTION_SITUATION` | Érvénytelen tranzakciós helyzet |
| 5604 | `INVALID_RETAIL_DATA` | Érvénytelen kiskereskedelmi adatok |
| 5605 | `INVALID_DEVICE` | Érvénytelen eszköz |
| 5606 | `INVALID_ACCOUNT_ID` | Érvénytelen számlaazonosító |
| 5607 | `INVALID_CUSTOMER_DATA` | Érvénytelen ügyfél adatok |
| 5608 | `INVALID_VERIFICATION_CODE` | Érvénytelen ellenőrző kód |

#### Részletfizetési hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5700 | `MISSING_AUTH_COMMUNICATION` | Hiányzó sikeres hitelesítési kommunikáció |
| 5701 | `RECOMMENDATION_ALREADY_SENT` | Ajánlás már elküldve |
| 5702 | `MISSING_INSTALLMENT_DATA` | Hiányzó részletfizetési adat |
| 5703 | `INVALID_OPTION_INDEX` | Érvénytelen opció index |
| 5704 | `DOMAIN_SELECTION_NOT_AVAILABLE` | Tartomány választás nem elérhető |
| 5705 | `FULL_AMOUNT_PAYMENT_NOT_AVAILABLE` | Teljes összegű fizetés nem elérhető |
| 5706 | `ACQUIRING_CALL_ERROR` | Hiba az acquiring hívás során |
| 5707 | `INSTALLMENT_DATA_PARSE_ERROR` | Részletfizetési adat értelmezési hiba |
| 5708 | `INVALID_INSTALLMENT_NUMBER` | Érvénytelen részletfizetési szám |
| 5709 | `MISSING_INSTALLMENT_OPTION` | Hiányzó részletfizetési opció |
| 5710 | `MISSING_RECOMMENDATION_COMMUNICATION` | Hiányzó sikeres ajánlási kommunikáció |
| 5711 | `SETTLEMENT_ACCOUNT_ID_REQUIRED` | Elszámolószámla-azonosító szükséges |
| 5712 | `SERIES_SIZE_REQUIRED` | Sorozat méret szükséges |

#### Kártya és API verzió hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5812 | `INVALID_CARD_TYPE` | Érvénytelen kártyatípus |
| 5813 | `CARD_TRANSACTION_REJECTED` | Kártya / tranzakció elutasítva |
| 5814 | `API_V1_DISABLED` | API v1 verziója le van tiltva |

#### Mobil alkalmazás hibák

| Kód | Konstans | Leírás |
|-----|------|--------|
| 5900 | `INVALID_APP_PLATFORM` | Érvénytelen alkalmazás platform |
| 5901 | `INVALID_TIMESTAMP_APP` | Érvénytelen időbélyeg |
| 5902 | `MOBILE_APP_NOT_FOUND` | Mobil alkalmazás nem található |
| 5903 | `DEEPLINK_DATA_NOT_FOUND` | Deeplink adatcsomag nem található |
| 5904 | `PLATFORM_OR_INTERNAL_IDS_REQUIRED` | Platform vagy belső azonosítók szükségesek |
| 5905 | `RETURN_URLS_REQUIRED` | Visszatérő URL-ek szükségesek |
| 5906 | `MULTIPLE_RETURN_URLS` | Több visszatérő URL megadva |

### RTP hibák (6xxx)

| Kód | Konstans | Leírás |
|-----|------|--------|
| 6100 | `RTP_NOT_ENABLED` | RTP nem engedélyezett |
| 6101 | `RTP_INVALID_BATCH_REF` | Érvénytelen csomag hivatkozás |
| 6102 | `RTP_INVALID_ORDER_REF` | Érvénytelen rendelési hivatkozás |
| 6103 | `RTP_INVALID_TOTAL` | Érvénytelen teljes összeg |
| 6104 | `RTP_INVALID_CURRENCY` | Érvénytelen pénznem |
| 6105 | `RTP_CUSTOMER_REQUIRED` | Ügyfél szükséges |
| 6106 | `RTP_EMAIL_OR_ACCOUNT_REQUIRED` | Szükséges az ügyfél e-mail címe vagy bankszámlaszáma |
| 6107 | `RTP_INVALID_EMAIL` | Érvénytelen ügyfél e-mail cím |
| 6108 | `RTP_INVALID_ACCOUNT_NUMBER` | Érvénytelen ügyfél bankszámlaszám |
| 6109 | `RTP_INVALID_RECURRING_TIMES` | Érvénytelen ismétlődő idők |
| 6110 | `RTP_RECURRING_UNTIL_REQUIRED` | Szükséges az ismétlődés időtartama |
| 6111 | `RTP_RECURRING_UNTIL_EXCEEDED` | Az ismétlődés időtartama túllépve |
| 6112 | `RTP_INVALID_RECURRING_DAY` | Érvénytelen ismétlődő nap |
| 6113 | `RTP_INVALID_RECURRING_INTERVAL` | Érvénytelen ismétlődő intervallum |
| 6114 | `RTP_EMPTY_PAYMENTS` | Üres fizetések |
| 6115 | `RTP_INVALID_PAYMENT_RESULT` | Érvénytelen fizetési eredmény |
| 6116 | `RTP_INVALID_MERCHANT` | Érvénytelen kereskedő |
| 6117 | `RTP_SDK_VERSION_REQUIRED` | Szükséges az SDK verziója |
| 6118 | `RTP_TRANSACTION_ALREADY_EXISTS` | A tranzakció már létezik |
| 6119 | `RTP_INVALID_LANGUAGE` | Érvénytelen nyelv |
| 6120 | `RTP_INVALID_TRANSACTION_STATE` | Érvénytelen tranzakciós állapot |
| 6121 | `RTP_INVALID_BATCH_OR_ORDER_REF` | Érvénytelen csomag vagy rendelési hivatkozás |
| 6122 | `RTP_INVALID_QUERY_PARAMS` | Érvénytelen lekérdezési paraméterek |
| 6123 | `RTP_ORDER_ID_SIZE_EXCEEDED` | Rendelési azonosító méret túllépés |
| 6124 | `RTP_FROM_AFTER_UNTIL` | A kezdő dátum a záró dátum után van |
| 6125 | `RTP_FROM_AND_UNTIL_REQUIRED` | Kezdő és záró dátum együtt szükséges |
| 6126 | `RTP_MISSING_RTP_ID` | Hiányzó RTP azonosító |
| 6127 | `RTP_INVALID_STATE` | Érvénytelen állapot |
| 6128 | `RTP_INVALID_DEADLINE` | Érvénytelen határidő |
| 6129 | `RTP_ORDER_REF_OR_TRANSACTION_ID_REQUIRED` | Lekérdezéshez rendelési hivatkozás vagy tranzakcióazonosító szükséges |
| 6130 | `RTP_GIRO_ERROR` | Giro hiba |
| 6131 | `RTP_TRANSACTION_NOT_FOUND` | A tranzakció nem létezik |
| 6132 | `RTP_CUSTOMER_OR_ACCOUNT_REQUIRED` | Ügyfél vagy bankszámla szükséges |
| 6133 | `RTP_COMMENT_TOO_LONG` | Túl hosszú közlemény |
| 6134 | `RTP_ACCOUNT_ALREADY_SET` | A bankszámla már be van állítva |
| 6135 | `RTP_TRANSACTION_COUNT_EXCEEDED` | Tranzakciók számának túllépése |
| 6136 | `RTP_EMPTY_PAYMENT_AMOUNT` | Üres fizetendő összeg RTP-nél |

#### RTP státuszok

| Kód | Konstans | Leírás |
|-----|------|--------|
| 6140 | `RTP_TRANSACTION_INIT` | Tranzakció inicializálása |
| 6141 | `RTP_WAITING_FOR_ACCOUNT_DATA` | Várakozás a bankszámla adatokra |
| 6142 | `RTP_READY_TO_SEND` | A tranzakció elküldésre kész |
| 6143 | `RTP_TRANSACTION_SENT` | A tranzakció elküldve |
| 6144 | `RTP_TRANSACTION_RECEIVED` | A tranzakció fogadva |
| 6145 | `RTP_TRANSACTION_ACCEPTED` | A tranzakció elfogadva |
| 6146 | `RTP_TRANSACTION_REJECTED` | A tranzakció elutasítva |
| 6147 | `RTP_TRANSACTION_EXPIRED` | A tranzakció lejárt |
| 6148 | `RTP_TRANSACTION_REVERSED` | A tranzakció visszafordítva |
| 6149 | `RTP_TRANSACTION_FAILED` | Sikertelen tranzakció |
| 6150 | `RTP_TRANSACTION_IMMUTABLE` | Változtathatatlan tranzakció |
| 6151 | `RTP_TRANSACTION_PAID` | Fizetett tranzakció |
| 6153 | `RTP_TRANSACTION_NOT_FOUND_2` | Tranzakció nem található |
| 6154 | `RTP_TRANSACTION_FINAL_STATE` | Tranzakció végállapotban |
| 6155 | `RTP_INVALID_PARTNER_ACCOUNT` | Érvénytelen partner bankszámla |
| 6156 | `RTP_REVERSAL_IN_PROGRESS` | Visszafordítás folyamatban |
| 6157 | `RTP_TRANSACTIONS_REQUIRED` | Tranzakciók szükségesek |
| 6999 | `RTP_GENERAL_ERROR` | Általános RTP hiba |

### Elszámolási hibák (7xxx)

| Kód | Konstans | Leírás |
|-----|------|--------|
| 7100 | `SETTLEMENT_MERCHANT_NOT_FOUND` | A kereskedő nem található |
| 7999 | `SETTLEMENT_GENERAL_ERROR` | Általános hiba |
