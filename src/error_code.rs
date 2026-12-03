//! The error codes of SimplePay's API, with SimplePay's descriptions of them.

use std::fmt;

use serde::{Deserialize, Serialize};

/// An error code from the `errorCodes` list of a SimplePay response.
///
/// SimplePay adds codes over time, so every number is a valid `ErrorCode`: one the package
/// doesn't know has no [`description`](Self::description). The codes it knows are associated
/// constants, such as [`ErrorCode::THREE_DS_CHALLENGE_REDIRECT`].
///
/// ```
/// use netipar_simplepay::ErrorCode;
///
/// let code = ErrorCode::new(5083);
///
/// assert_eq!(code, ErrorCode::TOKEN_TIMES_REQUIRED);
/// assert_eq!(code.description(), Some("Token times szükséges"));
/// assert_eq!(code.to_string(), "[5083] Token times szükséges");
///
/// assert_eq!(ErrorCode::new(99999).to_string(), "[99999] Ismeretlen hibakód");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ErrorCode(u32);

impl ErrorCode {
    /// The error code with the given number.
    #[must_use]
    pub const fn new(code: u32) -> Self {
        Self(code)
    }

    /// The code's number.
    #[must_use]
    pub const fn code(self) -> u32 {
        self.0
    }

    /// SimplePay's description of the code, in Hungarian, or `None` for a code the package
    /// doesn't know.
    #[must_use]
    pub fn description(self) -> Option<&'static str> {
        Self::KNOWN
            .iter()
            .find(|(code, _)| *code == self.0)
            .map(|(_, description)| *description)
    }
}

impl From<u32> for ErrorCode {
    fn from(code: u32) -> Self {
        Self(code)
    }
}

impl From<ErrorCode> for u32 {
    fn from(code: ErrorCode) -> Self {
        code.0
    }
}

/// Writes the code with its description, such as `[5083] Token times szükséges`. A code the
/// package doesn't know reads `Ismeretlen hibakód` (unknown error code).
impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self.description().unwrap_or("Ismeretlen hibakód");

        write!(f, "[{}] {description}", self.0)
    }
}

/// Defines the known codes in one place: each row becomes an associated constant and an entry of
/// the table that `description` reads.
macro_rules! known_codes {
    ($( $name:ident = $code:literal => $description:literal, )+) => {
        impl ErrorCode {
            $(
                // The description is SimplePay's own text, so product names in it stay as written.
                #[allow(clippy::doc_markdown)]
                #[doc = $description]
                pub const $name: Self = Self($code);
            )+

            const KNOWN: &'static [(u32, &'static str)] = &[ $( ($code, $description), )+ ];
        }
    };
}

// The rows mirror the cases of `Netipar\SimplePay\Enums\ErrorCode` in the PHP package, which
// follows SimplePay's official error code list. Add a new code to both packages.
known_codes! {
    GENERAL_ERROR = 999 => "Általános hibakód",
    INTERNAL_ERROR = 1529 => "SimplePay belső hiba",
    INVALID_PASSWORD = 2003 => "Megadott jelszó érvénytelen",
    GENERAL_ERROR_2 = 2004 => "Általános hibakód",
    MERCHANT_NOT_FOUND = 2006 => "Megadott kereskedő nem található",
    INVALID_EMAIL = 2008 => "Megadott e-mail nem megfelelő",
    INVALID_TRANSACTION_ID = 2010 => "Megadott tranzakcióazonosító nem megfelelő",
    INSUFFICIENT_FUNDS = 2013 => "Nincs elég fedezet a kártyán",
    PASSWORD_REQUIRED = 2014 => "Fizetéshez jelszó szükséges",
    PAYMENT_CANCELLED_BY_USER = 2016 => "A felhasználó megszakította a fizetést",
    ACQUIRER_TIMEOUT = 2019 => "Időtúllépés az elfogadói kommunikációban",
    ACQUIRER_ERROR = 2020 => "Elfogadó bank oldali hiba",
    INTERACTIVE_3DS_REQUIRED = 2021 => "Kártyakibocsátó interaktív 3DS ellenőrzést igényel",
    REPEATED_3DS_FAILED = 2023 => "A megismételt 3DS ellenőrzés is sikertelen",
    CARD_NOT_DELETABLE_OR_INVALID_AMOUNT = 2030 => "Kártya nem törölhető, mert egyenlege pozitív / Megadott összeg helytelen",
    INVALID_CURRENCY = 2040 => "Érvénytelen devizanem",
    CARD_INACTIVE = 2063 => "Kártya inaktív",
    INVALID_CARD_DATA = 2064 => "Hibás bankkártya adatok",
    CARD_NOT_CHARGEABLE_OR_LIMIT_EXCEEDED = 2066 => "Kártya nem terhelhető / limittúllépés miatt",
    CARD_DATA_ERROR_OR_NOT_EXIST = 2068 => "Kártya adat hiba / nem létező kártya",
    INVALID_CARD_DATA_OR_NOT_EXIST = 2071 => "Hibás bankkártya adatok / nem létező kártya",
    INVALID_CARD_DATA_CHECK_REQUIRED = 2072 => "Hibásan megadott bankkártya adatok, ellenőrzés szükséges",
    INVALID_CARD_DATA_CHECK_REQUIRED_2 = 2073 => "Hibásan megadott bankkártya adatok, ellenőrzés szükséges",
    CARDHOLDER_NAME_TOO_LONG = 2074 => "Kártyabirtokos neve több, mint 32 karakter",
    INVALID_CVC = 2077 => "Érvénytelen CVC",
    GENERAL_CARD_ERROR = 2078 => "Általános hiba, a kártyakibocsátó bank nem adja meg a hiba okát",
    ACQUIRER_NOT_AVAILABLE = 2079 => "A routingnak megfelelő elfogadó bank nem érhető el",
    INVALID_INPUT_CODE = 2130 => "Helytelen bemeneti kód",
    INVALID_ADDRESS = 2131 => "Helytelen cím megadás",
    INVALID_BIRTH_DATE = 2132 => "Helytelen születési dátum",
    INTERNAL_ERROR_2 = 2999 => "SimplePay belső hiba",
    GENERAL_3DS_ERROR = 3000 => "Általános 3DS hiba",
    INVALID_3DS_RESPONSE = 3001 => "Érvénytelen 3DS válaszüzenet",
    THREE_DS_PROCESS_ERROR = 3002 => "3DS folyamat hiba",
    THREE_DS_PROCESS_ERROR_2 = 3003 => "3DS folyamat hiba",
    THREE_DS_CHALLENGE_REDIRECT = 3004 => "Redirect 3DS challenge folyamán",
    THREE_DS_INTERACTIVE_AUTH_REQUIRED = 3005 => "3DS interaktív azonosítás szükséges",
    THREE_DS_CARD_ASSOCIATION_TIMEOUT = 3006 => "3DS folyamat hiba - Kártyatársasági válasz nem, vagy késve érkezik meg",
    THREE_DS_NOT_CAPABLE_CARD = 3012 => "3DS folyamat hiba, nem 3DS képes kártya",
    THREE_DS_PROCESS_ERROR_3 = 3013 => "3DS folyamat hiba",
    INVALID_3DS_VERSION = 3102 => "Érvénytelen 3DS verzió",
    THREE_DS_DATA_FORMAT_ERROR = 3203 => "3DS adat formátum hiba, vagy szükséges adat hiánya",
    THREE_DS_INTERNAL_ERROR = 3303 => "3DS belső hiba, érvénytelen 3DS végpont",
    THREE_DS_VERIFICATION_TIMEOUT = 3402 => "3DS ellenőrzési folyamat időtúllépés",
    THREE_DS_TEMPORARY_ERROR = 3403 => "3DS átmeneti rendszerhiba",
    THREE_DS_PERMANENT_ERROR = 3404 => "3DS tartósan fennálló rendszerhiba",
    THREE_DS_ACS_CANCELLED_BY_USER = 3501 => "3DS ACS - a felhasználó megszakította az interaktív azonosítást",
    THREE_DS_ACS_TIMEOUT = 3504 => "3DS ACS timeout, kártyakibocsátó bank oldal",
    THREE_DS_ACS_NO_RESPONSE = 3505 => "3DS ACS timeout, kártyakibocsátó bank oldalról nem érkezik válasz",
    THREE_DS_ACS_TRANSACTION_ERROR = 3506 => "3DS ACS tranzakció hiba, kártyakibocsátó bank oldali",
    THREE_DS_ACS_UNKNOWN_ERROR = 3507 => "3DS ACS ismeretlen hiba, kártyakibocsátó bank oldal",
    THREE_DS_ACS_COMPONENT_ERROR = 3508 => "3DS ACS tranzakció hiba, kártyakibocsátó bank oldali komponensben",
    API_GENERAL_ERROR = 5000 => "Általános hibakód",
    MERCHANT_ACCOUNT_NOT_FOUND = 5010 => "A kereskedői fiók nem található",
    TRANSACTION_NOT_FOUND = 5011 => "A tranzakció nem található",
    MERCHANT_ACCOUNT_MISMATCH = 5012 => "A kereskedői fiók nem egyezik meg",
    TRANSACTION_ALREADY_EXISTS = 5013 => "A tranzakció már létezik",
    INVALID_TRANSACTION_TYPE = 5014 => "A tranzakció nem megfelelő típusú",
    TRANSACTION_IN_PAYMENT = 5015 => "A tranzakció éppen fizetés alatt",
    TRANSACTION_TIMEOUT = 5016 => "Tranzakció időtúllépés",
    TRANSACTION_ABORTED = 5017 => "A tranzakció meg lett szakítva",
    TRANSACTION_ALREADY_PAID = 5018 => "A tranzakció már kifizetésre került",
    INVALID_TRANSACTION_IDENTIFIER = 5019 => "Érvénytelen tranzakcióazonosító",
    ORIGINAL_TOTAL_CHECK_FAILED = 5020 => "Az eredeti tranzakcióösszeg ellenőrzése sikertelen",
    TRANSACTION_ALREADY_FINISHED = 5021 => "A tranzakció már lezárásra került",
    TRANSACTION_INVALID_STATE = 5022 => "A tranzakció nem a kéréshez elvárt állapotban van",
    UNKNOWN_CURRENCY = 5023 => "Ismeretlen / nem megfelelő fiók devizanem",
    INVALID_EMAIL_ADDRESS = 5024 => "Érvénytelen e-mail cím",
    INVALID_NAME = 5025 => "Érvénytelen név",
    TRANSACTION_BLOCKED_BY_FRAUD = 5026 => "Tranzakció letiltva (sikertelen fraud-vizsgálat)",
    TRANSACTION_LOCK_ERROR = 5027 => "Tranzakció zárolási probléma",
    TRANSACTION_NOT_RECONCILED = 5028 => "A tranzakció nem egyeztetett",
    TRANSACTION_NOT_REFUNDED = 5029 => "A tranzakció még nem került visszatérítésre",
    OPERATION_NOT_ALLOWED = 5030 => "A művelet nem engedélyezett",
    REFUND_CANCEL_NOT_ALLOWED = 5033 => "Visszatérítési tranzakció törlése nem engedélyezett",
    STORED_CARD_NOT_FOUND = 5040 => "Tárolt kártya nem található",
    STORED_CARD_EXPIRED = 5041 => "Tárolt kártya lejárt",
    STORED_CARD_DEACTIVATED = 5042 => "Tárolt kártya inaktiválva",
    PHANTOM_STORED_CARD = 5043 => "Fantom tárolt kártya",
    RECURRING_NOT_ENABLED = 5044 => "Recurring nincs engedélyezve",
    RECURRING_REMOTE_ID_REQUIRED = 5045 => "Ismétlődő regisztrációhoz távoli azonosító szükséges",
    RECURRING_IDTS_REQUIRED = 5046 => "Ismétlődő regisztrációhoz IDTS szükséges",
    RECURRING_DUPLICATE_IDTS = 5047 => "Ismétlődő IDTS",
    RECURRING_UNTIL_REQUIRED = 5048 => "Recurring until szükséges",
    RECURRING_UNTIL_MISMATCH = 5049 => "Recurring until eltér",
    INVALID_PAYMENT_METHOD = 5050 => "Érvénytelen fizetési módszer",
    INVALID_REFERENCE_NUMBER = 5051 => "Érvénytelen referencia szám",
    INVALID_EXTERNAL_REFERENCE = 5052 => "Érvénytelen külső referencia",
    INVALID_TIMESTAMP = 5053 => "Érvénytelen időbélyeg",
    INVALID_BILLING_FIRST_NAME = 5054 => "Érvénytelen számlázási keresztnév",
    INVALID_BILLING_LAST_NAME = 5055 => "Érvénytelen számlázási vezetéknév",
    INVALID_BILLING_EMAIL = 5056 => "Érvénytelen számlázási e-mail cím",
    INVALID_BILLING_PHONE = 5057 => "Érvénytelen számlázási telefonszám",
    INVALID_BILLING_ADDRESS = 5058 => "Érvénytelen számlázási cím",
    INVALID_BILLING_CITY = 5059 => "Érvénytelen számlázási város",
    INVALID_SHIPPING_FIRST_NAME = 5060 => "Érvénytelen szállítási keresztnév",
    INVALID_SHIPPING_LAST_NAME = 5061 => "Érvénytelen szállítási vezetéknév",
    INVALID_SHIPPING_PHONE = 5062 => "Érvénytelen szállítási telefonszám",
    INVALID_SHIPPING_ADDRESS = 5063 => "Érvénytelen szállítási cím",
    INVALID_SHIPPING_CITY = 5064 => "Érvénytelen szállítási város",
    INVALID_AMOUNT = 5065 => "Érvénytelen összeg",
    INVALID_CURRENCY_CODE = 5066 => "Érvénytelen pénznem",
    MISSING_BILLING_EMAIL = 5067 => "Kötelező számlázási e-mail cím hiányzik",
    INVALID_SHIPPING_EMAIL = 5068 => "Érvénytelen szállítási e-mail cím",
    MAX_AMOUNT_EXCEEDED = 5069 => "Elérte a maximálisan megengedett összeget",
    DIRECT_PAYMENT_CREATION_ERROR = 5070 => "Hiba az új közvetlen fizetés létrehozásakor",
    STORED_CARD_INVALID_LENGTH = 5071 => "Tárolt kártya érvénytelen hossz",
    STORED_CARD_INVALID_OPERATION = 5072 => "Tárolt kártya érvénytelen művelet",
    ORIGINAL_ID_MISMATCH_ON_RECURRING = 5080 => "Eredeti azonosító eltérés az ismétlődő regisztrációnál",
    RECURRING_TOKEN_NOT_FOUND = 5081 => "Recurring token nem található",
    RECURRING_TOKEN_IN_USE = 5082 => "Recurring token használatban",
    TOKEN_TIMES_REQUIRED = 5083 => "Token times szükséges",
    TOKEN_TIMES_TOO_LARGE = 5084 => "Token times túl nagy",
    TOKEN_UNTIL_REQUIRED = 5085 => "Token until szükséges",
    TOKEN_UNTIL_TOO_LARGE = 5086 => "Token until túl nagy",
    TOKEN_MAX_AMOUNT_REQUIRED = 5087 => "Token maxAmount szükséges",
    TOKEN_MAX_AMOUNT_TOO_LARGE = 5088 => "Token maxAmount túl nagy",
    RECURRING_AND_ONECLICK_CONFLICT = 5089 => "Recurring és oneclick regisztráció egyszerre nem indítható",
    RECURRING_TOKEN_REQUIRED = 5090 => "Recurring token szükséges",
    RECURRING_TOKEN_INACTIVE = 5091 => "Recurring token inaktív",
    RECURRING_TOKEN_EXPIRED = 5092 => "Recurring token lejárt",
    RECURRING_ACCOUNT_MISMATCH = 5093 => "Recurring account eltérés",
    INVALID_TIMEOUT_DEFINITION = 5094 => "Érvénytelen időtúllépés meghatározás",
    PRESELECTED_METHOD_REQUIRED = 5095 => "Előre kiválasztott fizetési mód szükséges",
    EAM_NOT_ENABLED = 5096 => "Az EAM használata nem engedélyezett",
    INVALID_EAM_TYPE = 5097 => "Érvénytelen EAM típus",
    INVALID_SIGNATURE = 5100 => "Érvénytelen aláírás",
    MISSING_ORDER_REF = 5101 => "Hiányzó rendelési hivatkozás",
    MISSING_ORDER_AMOUNT = 5102 => "Hiányzó rendelési összeg",
    MISSING_ORDER_CURRENCY = 5103 => "Hiányzó rendelési pénznem",
    MISSING_DATE = 5104 => "Hiányzó dátum",
    CONFIRMATION_ERROR = 5105 => "Hiba a megerősítés során",
    INVALID_REFUND_AMOUNT = 5106 => "Érvénytelen visszatérítési összeg",
    INVALID_REFUND_TOTAL = 5110 => "Nem megfelelő visszatérítendő összeg",
    ORDER_REF_OR_TRANSACTION_ID_REQUIRED = 5111 => "Az orderRef és a transactionId közül az egyik küldése kötelező",
    SDK_VERSION_REQUIRED = 5113 => "Az sdkVersion kötelező",
    MISSING_IOS_MERCHANT_ID = 5150 => "Hiányzó iOS kereskedő azonosító",
    MISSING_EXTERNAL_REFERENCE = 5151 => "Hiányzó külső referencia",
    INVALID_CARD_DETAILS = 5199 => "Érvénytelen kártyaadatok",
    INVALID_INVOICE = 5200 => "Érvénytelen számla",
    MISSING_MERCHANT_ID = 5201 => "A kereskedői fiók azonosítója hiányzik",
    ACCESS_DENIED = 5202 => "Hozzáférés megtagadva",
    INVALID_DATA = 5203 => "Érvénytelen adat",
    INVALID_PRODUCT_CODE = 5204 => "Érvénytelen termékkód",
    INVALID_PRODUCT_NAME = 5205 => "Érvénytelen terméknév",
    INVALID_PRODUCT_INFO = 5206 => "Érvénytelen termékinformáció",
    INVALID_PRODUCT_PRICE = 5207 => "Érvénytelen termékár",
    INVALID_VAT_VALUE = 5208 => "Érvénytelen ÁFA érték",
    INVALID_QUANTITY = 5209 => "Érvénytelen mennyiség",
    INVALID_PRODUCT_VARIANT = 5210 => "Érvénytelen termékváltozat",
    INVALID_PRODUCT_GROUP = 5211 => "Érvénytelen termékcsoport",
    INVALID_PRICE = 5212 => "Érvénytelen ár",
    MISSING_ORDER_REF_FIELD = 5213 => "A kereskedői tranzakcióazonosító hiányzik",
    INVALID_DATE = 5214 => "Érvénytelen dátum",
    INVALID_DISCOUNT = 5215 => "Érvénytelen kedvezmény",
    INVALID_SHIPPING_AMOUNT = 5216 => "Érvénytelen szállítási összeg",
    INVALID_METHOD = 5217 => "Érvénytelen módszer",
    INVALID_REDIRECT_URL = 5218 => "Érvénytelen visszairányítási URL",
    MISSING_OR_INVALID_CUSTOMER_EMAIL = 5219 => "Email cím hiányzik, vagy nem email formátumú",
    INVALID_LANGUAGE = 5220 => "A tranzakció nyelve nem megfelelő",
    INVALID_DISCOUNT_FORMAT = 5221 => "Érvénytelen kedvezmény formátum",
    INVALID_SHIPPING_FORMAT = 5222 => "Érvénytelen szállítási formátum",
    INVALID_OR_MISSING_CURRENCY = 5223 => "A tranzakció pénzneme nem megfelelő, vagy hiányzik",
    INVALID_TIME_LIMIT = 5224 => "Érvénytelen időkorlát",
    INVALID_WIRE_TRANSFER_TIME_LIMIT = 5225 => "Érvénytelen banki átutalási időkorlát",
    INVALID_COMMUNICATION_STATE = 5226 => "Érvénytelen kommunikációs állapot",
    INVALID_TIMEOUT_SPEC = 5227 => "Érvénytelen időtúllépés meghatározás",
    REFUND_LIMIT_EXCEEDED = 5228 => "Visszatérítési limit túllépve",
    REFUND_DEADLINE_EXPIRED = 5229 => "Visszatérítési határidő lejárt",
    REFUND_NOT_ALLOWED = 5230 => "Visszatérítés nem engedélyezett",
    USER_REDIRECT_REQUIRED = 5301 => "Felhasználó átirányítása szükséges",
    INVALID_REQUEST_SIGNATURE = 5302 => "Nem megfelelő aláírás a beérkező kérésben",
    INVALID_REQUEST_SIGNATURE_2 = 5303 => "Nem megfelelő aláírás a beérkező kérésben",
    TIMEOUT_FAILED_CALL = 5304 => "Időtúllépés miatt sikertelen hívás",
    FAILED_TRANSACTION_SEND = 5305 => "Sikertelen tranzakcióküldés az elfogadó felé",
    FAILED_TRANSACTION_CREATION = 5306 => "Sikertelen tranzakciólétrehozás",
    CURRENCY_MISMATCH = 5307 => "A kérésben megadott devizanem nem egyezik a fiókhoz beállítottal",
    TWO_STEP_NOT_ENABLED = 5308 => "A kétlépcsős tranzakcióindítás nem engedélyezett a kereskedői fiókon",
    MISSING_INVOICE_NAME = 5309 => "Számlázási adatokban a címzett hiányzik",
    MISSING_INVOICE_CITY = 5310 => "Számlázási adatokban a város kötelező",
    MISSING_INVOICE_ZIP = 5311 => "Számlázási adatokban az irányítószám kötelező",
    MISSING_INVOICE_ADDRESS = 5312 => "Számlázási adatokban a cím első sora kötelező",
    MISSING_ITEM_TITLE = 5313 => "A termék neve kötelező",
    MISSING_ITEM_PRICE = 5314 => "A termék egységára kötelező",
    MISSING_ITEM_QUANTITY = 5315 => "A rendelt mennyiség kötelező",
    MISSING_SHIPPING_NAME = 5316 => "Szállítási adatokban a címzett kötelező",
    MISSING_SHIPPING_CITY = 5317 => "Szállítási adatokban a város kötelező",
    MISSING_SHIPPING_ZIP = 5318 => "Szállítási adatokban az irányítószám kötelező",
    MISSING_SHIPPING_ADDRESS = 5319 => "Szállítási adatokban a cím első sora kötelező",
    MISSING_SDK_VERSION = 5320 => "Az sdkVersion kötelező",
    INVALID_JSON_FORMAT = 5321 => "Formátumhiba / érvénytelen JSON string",
    INVALID_COUNTRY = 5322 => "Érvénytelen ország",
    INVALID_FINISH_AMOUNT = 5323 => "Lezárás összege érvénytelen",
    ITEMS_OR_TOTAL_REQUIRED = 5324 => "Termékek listája vagy tranzakcióföösszeg szükséges",
    INVALID_URL = 5325 => "Érvénytelen URL",
    MISSING_CARD_ID = 5326 => "Hiányzó cardId",
    MAX_ORDER_REFS_EXCEEDED = 5327 => "Lekérdezendő orderRef-ek maximális számának túllépése",
    MAX_TRANSACTION_IDS_EXCEEDED = 5328 => "Lekérdezendő tranzakcióazonosítók maximális számának túllépése",
    QUERY_FROM_AFTER_UNTIL = 5329 => "Lekérdezésben a from az until időpontot meg kell előzze",
    QUERY_FROM_AND_UNTIL_REQUIRED = 5330 => "Lekérdezésben from és until együttesen adandó meg",
    INVALID_TRANSACTION_SOURCE = 5331 => "Érvénytelen tranzakció forrás",
    TRANSACTION_ID_AND_TARGET_REQUIRED = 5332 => "Tranzakcióazonosító és célpont szükséges",
    MISSING_TRANSACTION_ID = 5333 => "Hiányzó tranzakcióazonosító",
    CARD_DATA_REQUIRED = 5334 => "Bankkártya adatok szükségesek",
    CARD_BIN_REQUIRED = 5335 => "Bankkártya BIN szükséges",
    ANTI_FRAUD_HASH_REQUIRED = 5336 => "Csalásellenes hash szükséges",
    DATA_SERIALIZATION_ERROR = 5337 => "Hiba összetett adat szöveges formába írásakor",
    ACQUIRER_TRANSACTION_ID_REQUIRED = 5338 => "Acquirer tranzakcióazonosítója szükséges",
    QUERY_DATE_OR_IDS_REQUIRED = 5339 => "Lekérdezéshez az indítás időszaka vagy azonosítók szükségesek",
    TRANSACTION_NOT_WALLET_BOUND = 5340 => "A tranzakció nem tárcához kötött",
    PARTNER_OPTION_REQUIRED = 5341 => "Partner opció szükséges",
    PARTNER_ACCOUNTS_REQUIRED = 5342 => "Partner számlák szükségesek",
    INVALID_TRANSACTION_STATUS = 5343 => "Nem megfelelő tranzakcióstátusz",
    INVALID_TRANSACTION_STATUS_2 = 5344 => "Nem megfelelő tranzakcióstátusz",
    VAT_AMOUNT_BELOW_ZERO = 5345 => "ÁFA összege kisebb, mint 0",
    INVALID_TRANSACTION_MODE = 5346 => "Érvénytelen tranzakciós mód",
    INVALID_INSTALLMENT_PLAN = 5347 => "Érvénytelen részletfizetés",
    JWT_REQUIRED = 5348 => "JWT szükséges",
    TRANSACTION_NOT_ALLOWED_ON_ACCOUNT = 5349 => "A tranzakció nem engedélyezett az elszámoló fiókon",
    INVALID_EMAIL_FORMAT = 5350 => "Érvénytelen email",
    INVALID_DAY = 5351 => "Érvénytelen nap",
    SIMPLE_BUSINESS_ACCOUNT_ERROR = 5352 => "Simple business fiók hiba / nem létező fiók",
    INVALID_START_END_PARAMS = 5353 => "Érvénytelen kezdő és záró paraméterek",
    INVALID_DEVICE_ID = 5354 => "Érvénytelen eszközazonosító",
    NOT_SOFT_POS_ACCOUNT = 5355 => "Nem SoftPOS számla",
    INVALID_TEMPLATE = 5356 => "Érvénytelen sablon",
    INVALID_ORDER_REF_FORMAT = 5357 => "Érvénytelen rendelési hivatkozás",
    INVALID_PERIOD = 5358 => "Érvénytelen időszak",
    SOFT_POS_NOT_AVAILABLE = 5359 => "SoftPOS nem elérhető",
    REMOTE_ASSIGNMENT_FAILED = 5360 => "A tranzakció távoli hozzárendelése sikertelen",
    REMOTE_DELETION_FAILED = 5361 => "A tranzakció távoli törlése sikertelen",
    REMOTE_EXPIRATION_FAILED = 5362 => "A tranzakció távoli lejáratának beállítása sikertelen",
    ORIGINAL_TRANSACTION_REQUIRED = 5363 => "Eredeti tranzakció szükséges",
    INVALID_ADDITIONAL_INFO = 5364 => "Érvénytelen további információ",
    PARTNER_ID_REQUIRED = 5365 => "Partner azonosító megadása kötelező",
    INVALID_EAM_STATUS = 5366 => "Érvénytelen EAM állapot",
    PAYMENT_REFERENCE_REQUIRED = 5367 => "Fizetési hivatkozás megadása kötelező",
    DEBTOR_BIC_REQUIRED = 5368 => "Adós bankjának BIC kódja szükséges",
    END_TO_END_ID_REQUIRED = 5369 => "End-to-end azonosító megadása kötelező",
    INVALID_ITEM_PRICE = 5370 => "Érvénytelen termékár",
    INVALID_ITEM_QUANTITY = 5371 => "Érvénytelen termékmennyiség",
    AMOUNT_PAID_TO_MERCHANT = 5372 => "Összeg kifizetve a kereskedőnek",
    APPLE_PAY_NOT_ENABLED = 5373 => "Apple Pay nem engedélyezett",
    EMAIL_PARAMS_REQUIRED = 5380 => "E-mail paraméterek szükségesek",
    EMAIL_TYPE_REQUIRED = 5381 => "E-mail típus szükséges",
    CUSTOMER_EMAIL_REQUIRED = 5382 => "Ügyfél e-mail címe szükséges",
    INVALID_SALT_LENGTH = 5401 => "Érvénytelen salt, nem 32-64 hosszú",
    TRANSACTION_BASE_REQUIRED = 5402 => "Tranzakció alapja szükséges",
    SIMPLE_TRANSACTION_IN_PAYMENT = 5403 => "Simple tranzakció a fizetés alatt",
    INVALID_TRANSACTION_STATE = 5404 => "Érvénytelen tranzakció állapot",
    TRANSACTION_NOT_IN_CDE_SESSION = 5405 => "A tranzakció nem CDE munkamenetben van",
    WIRE_TRANSACTION_CREATED = 5413 => "Létrejött utalási tranzakció",
    BROWSER_ACCEPT_REQUIRED = 5501 => "Böngésző accept kötelező",
    BROWSER_AGENT_REQUIRED = 5502 => "Böngésző agent kötelező",
    BROWSER_IP_REQUIRED = 5503 => "Böngésző ip kötelező",
    BROWSER_JAVA_REQUIRED = 5504 => "Böngésző java kötelező",
    BROWSER_LANGUAGE_REQUIRED = 5505 => "Böngésző nyelv kötelező",
    BROWSER_COLOR_REQUIRED = 5506 => "Böngésző szín kötelező",
    BROWSER_HEIGHT_REQUIRED = 5507 => "Böngésző magasság kötelező",
    BROWSER_WIDTH_REQUIRED = 5508 => "Böngésző szélesség kötelező",
    BROWSER_TZ_REQUIRED = 5509 => "Böngésző tz kötelező",
    INVALID_TYPE = 5530 => "Érvénytelen type",
    RAVEN_CALL_ERROR = 5555 => "Hiba a Raven hívás során",
    INVALID_IDENTIFICATION_CODE = 5601 => "Érvénytelen azonosító kód",
    INVALID_MESSAGE = 5602 => "Érvénytelen üzenet",
    INVALID_TRANSACTION_SITUATION = 5603 => "Érvénytelen tranzakciós helyzet",
    INVALID_RETAIL_DATA = 5604 => "Érvénytelen kiskereskedelmi adatok",
    INVALID_DEVICE = 5605 => "Érvénytelen eszköz",
    INVALID_ACCOUNT_ID = 5606 => "Érvénytelen számlaazonosító",
    INVALID_CUSTOMER_DATA = 5607 => "Érvénytelen ügyfél adatok",
    INVALID_VERIFICATION_CODE = 5608 => "Érvénytelen ellenőrző kód",
    MISSING_AUTH_COMMUNICATION = 5700 => "Hiányzó sikeres hitelesítési kommunikáció",
    RECOMMENDATION_ALREADY_SENT = 5701 => "Ajánlás már elküldve",
    MISSING_INSTALLMENT_DATA = 5702 => "Hiányzó részletfizetési adat",
    INVALID_OPTION_INDEX = 5703 => "Érvénytelen opció index",
    DOMAIN_SELECTION_NOT_AVAILABLE = 5704 => "Tartomány választás nem elérhető",
    FULL_AMOUNT_PAYMENT_NOT_AVAILABLE = 5705 => "Teljes összegű fizetés nem elérhető",
    ACQUIRING_CALL_ERROR = 5706 => "Hiba az acquiring hívás során",
    INSTALLMENT_DATA_PARSE_ERROR = 5707 => "Részletfizetési adat értelmezési hiba",
    INVALID_INSTALLMENT_NUMBER = 5708 => "Érvénytelen részletfizetési szám",
    MISSING_INSTALLMENT_OPTION = 5709 => "Hiányzó részletfizetési opció",
    MISSING_RECOMMENDATION_COMMUNICATION = 5710 => "Hiányzó sikeres ajánlási kommunikáció",
    SETTLEMENT_ACCOUNT_ID_REQUIRED = 5711 => "Elszámolószámla-azonosító szükséges",
    SERIES_SIZE_REQUIRED = 5712 => "Sorozat méret szükséges",
    INVALID_CARD_TYPE = 5812 => "Érvénytelen kártyatípus",
    CARD_TRANSACTION_REJECTED = 5813 => "Kártya / tranzakció elutasítva",
    API_V1_DISABLED = 5814 => "API v1 verziója le van tiltva",
    INVALID_APP_PLATFORM = 5900 => "Érvénytelen alkalmazás platform",
    INVALID_TIMESTAMP_APP = 5901 => "Érvénytelen időbélyeg",
    MOBILE_APP_NOT_FOUND = 5902 => "Mobil alkalmazás nem található",
    DEEPLINK_DATA_NOT_FOUND = 5903 => "Deeplink adatcsomag nem található",
    PLATFORM_OR_INTERNAL_IDS_REQUIRED = 5904 => "Platform vagy belső azonosítók szükségesek",
    RETURN_URLS_REQUIRED = 5905 => "Visszatérő URL-ek szükségesek",
    MULTIPLE_RETURN_URLS = 5906 => "Több visszatérő URL megadva",
    RTP_NOT_ENABLED = 6100 => "RTP nem engedélyezett",
    RTP_INVALID_BATCH_REF = 6101 => "Érvénytelen csomag hivatkozás",
    RTP_INVALID_ORDER_REF = 6102 => "Érvénytelen rendelési hivatkozás",
    RTP_INVALID_TOTAL = 6103 => "Érvénytelen teljes összeg",
    RTP_INVALID_CURRENCY = 6104 => "Érvénytelen pénznem",
    RTP_CUSTOMER_REQUIRED = 6105 => "Ügyfél szükséges",
    RTP_EMAIL_OR_ACCOUNT_REQUIRED = 6106 => "Szükséges az ügyfél e-mail címe vagy bankszámlaszáma",
    RTP_INVALID_EMAIL = 6107 => "Érvénytelen ügyfél e-mail cím",
    RTP_INVALID_ACCOUNT_NUMBER = 6108 => "Érvénytelen ügyfél bankszámlaszám",
    RTP_INVALID_RECURRING_TIMES = 6109 => "Érvénytelen ismétlődő idők",
    RTP_RECURRING_UNTIL_REQUIRED = 6110 => "Szükséges az ismétlődés időtartama",
    RTP_RECURRING_UNTIL_EXCEEDED = 6111 => "Az ismétlődés időtartama túllépve",
    RTP_INVALID_RECURRING_DAY = 6112 => "Érvénytelen ismétlődő nap",
    RTP_INVALID_RECURRING_INTERVAL = 6113 => "Érvénytelen ismétlődő intervallum",
    RTP_EMPTY_PAYMENTS = 6114 => "Üres fizetések",
    RTP_INVALID_PAYMENT_RESULT = 6115 => "Érvénytelen fizetési eredmény",
    RTP_INVALID_MERCHANT = 6116 => "Érvénytelen kereskedő",
    RTP_SDK_VERSION_REQUIRED = 6117 => "Szükséges az SDK verziója",
    RTP_TRANSACTION_ALREADY_EXISTS = 6118 => "A tranzakció már létezik",
    RTP_INVALID_LANGUAGE = 6119 => "Érvénytelen nyelv",
    RTP_INVALID_TRANSACTION_STATE = 6120 => "Érvénytelen tranzakciós állapot",
    RTP_INVALID_BATCH_OR_ORDER_REF = 6121 => "Érvénytelen csomag vagy rendelési hivatkozás",
    RTP_INVALID_QUERY_PARAMS = 6122 => "Érvénytelen lekérdezési paraméterek",
    RTP_ORDER_ID_SIZE_EXCEEDED = 6123 => "Rendelési azonosító méret túllépés",
    RTP_FROM_AFTER_UNTIL = 6124 => "A kezdő dátum a záró dátum után van",
    RTP_FROM_AND_UNTIL_REQUIRED = 6125 => "Kezdő és záró dátum együtt szükséges",
    RTP_MISSING_RTP_ID = 6126 => "Hiányzó RTP azonosító",
    RTP_INVALID_STATE = 6127 => "Érvénytelen állapot",
    RTP_INVALID_DEADLINE = 6128 => "Érvénytelen határidő",
    RTP_ORDER_REF_OR_TRANSACTION_ID_REQUIRED = 6129 => "Lekérdezéshez rendelési hivatkozás vagy tranzakcióazonosító szükséges",
    RTP_GIRO_ERROR = 6130 => "Giro hiba",
    RTP_TRANSACTION_NOT_FOUND = 6131 => "A tranzakció nem létezik",
    RTP_CUSTOMER_OR_ACCOUNT_REQUIRED = 6132 => "Ügyfél vagy bankszámla szükséges",
    RTP_COMMENT_TOO_LONG = 6133 => "Túl hosszú közlemény",
    RTP_ACCOUNT_ALREADY_SET = 6134 => "A bankszámla már be van állítva",
    RTP_TRANSACTION_COUNT_EXCEEDED = 6135 => "Tranzakciók számának túllépése",
    RTP_EMPTY_PAYMENT_AMOUNT = 6136 => "Üres fizetendő összeg RTP-nél",
    RTP_TRANSACTION_INIT = 6140 => "Tranzakció inicializálása",
    RTP_WAITING_FOR_ACCOUNT_DATA = 6141 => "Várakozás a bankszámla adatokra",
    RTP_READY_TO_SEND = 6142 => "A tranzakció elküldésre kész",
    RTP_TRANSACTION_SENT = 6143 => "A tranzakció elküldve",
    RTP_TRANSACTION_RECEIVED = 6144 => "A tranzakció fogadva",
    RTP_TRANSACTION_ACCEPTED = 6145 => "A tranzakció elfogadva",
    RTP_TRANSACTION_REJECTED = 6146 => "A tranzakció elutasítva",
    RTP_TRANSACTION_EXPIRED = 6147 => "A tranzakció lejárt",
    RTP_TRANSACTION_REVERSED = 6148 => "A tranzakció visszafordítva",
    RTP_TRANSACTION_FAILED = 6149 => "Sikertelen tranzakció",
    RTP_TRANSACTION_IMMUTABLE = 6150 => "Változtathatatlan tranzakció",
    RTP_TRANSACTION_PAID = 6151 => "Fizetett tranzakció",
    RTP_TRANSACTION_NOT_FOUND_2 = 6153 => "Tranzakció nem található",
    RTP_TRANSACTION_FINAL_STATE = 6154 => "Tranzakció végállapotban",
    RTP_INVALID_PARTNER_ACCOUNT = 6155 => "Érvénytelen partner bankszámla",
    RTP_REVERSAL_IN_PROGRESS = 6156 => "Visszafordítás folyamatban",
    RTP_TRANSACTIONS_REQUIRED = 6157 => "Tranzakciók szükségesek",
    RTP_GENERAL_ERROR = 6999 => "Általános RTP hiba",
    SETTLEMENT_MERCHANT_NOT_FOUND = 7100 => "A kereskedő nem található",
    SETTLEMENT_GENERAL_ERROR = 7999 => "Általános hiba",
}
