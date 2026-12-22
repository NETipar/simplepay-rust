# Error codes

Every call of the package returns `netipar_simplepay::Error`. This guide shows how to handle it, then lists the error codes of SimplePay's API.

## The error

- `Error::Api`: SimplePay answered with error codes. The error keeps the codes and the whole response body.
- `Error::Http`: SimplePay answered with an HTTP error status.
- `Error::Transport`: SimplePay couldn't be reached, or it didn't answer in time.
- `Error::InvalidSignature`: a message from SimplePay has no signature, or the signature doesn't match the message.
- `Error::Json`: a response isn't the JSON the package expects.
- `Error::Malformed`: an incoming message isn't what it should be, such as a back URL parameter that isn't Base64.
- `Error::MerchantNotConfigured`, `Error::UnknownMerchant`: the currency or the merchant has no configured merchant account.
- `Error::TransactionNotFound`: a query found no transaction.

The enum can get new variants, so a `match` over it needs a catch-all arm.

## Handling API errors

```rust
use netipar_simplepay::{Error, ErrorCode};

fn describe(error: &Error) -> String {
    match error {
        Error::Api(api) if api.has(ErrorCode::INSUFFICIENT_FUNDS) => {
            "There is not enough money on the card.".to_owned()
        }
        // The message lists every code with its Hungarian description.
        Error::Api(api) => format!("SimplePay refused the request: {api}"),
        other => other.to_string(),
    }
}
```

`api.codes()` gives the codes in the order SimplePay sent them, `api.has(code)` tells whether one is among them, and `api.body()` is the whole response body.

## 3DS challenge

When the card issuer asks for a 3DS challenge, SimplePay answers with error code `3004` and a `redirectUrl`. Send the customer there; after the challenge SimplePay sends them to the request's `url`.

```rust
use netipar_simplepay::{Error, ErrorCode};

/// The URL of the 3DS challenge, when the error is one.
fn challenge_url(error: &Error) -> Option<&str> {
    match error {
        Error::Api(api) if api.has(ErrorCode::THREE_DS_CHALLENGE_REDIRECT) => {
            api.body()["redirectUrl"].as_str()
        }
        _ => None,
    }
}
```

`do_google_pay` handles this for you: it returns the URL in the response instead of failing; see [Google Pay](google-pay.md).

## `ErrorCode`

`ErrorCode` wraps a code's number. The codes the package knows are associated constants, each with SimplePay's Hungarian description; a code it doesn't know yet is still a valid `ErrorCode`.

```rust
use netipar_simplepay::ErrorCode;

let code = ErrorCode::new(5083);

assert_eq!(code, ErrorCode::TOKEN_TIMES_REQUIRED);
assert_eq!(code.description(), Some("Token times szükséges"));
assert_eq!(code.to_string(), "[5083] Token times szükséges");
assert_eq!(ErrorCode::new(99999).description(), None);
```

## The codes

The tables give each code with its constant and an English description.

### General Errors

| Code | Constant | Description |
|------|------|-------------|
| 999 | `GENERAL_ERROR` | General error |
| 1003 | `TRANSACTION_REJECTED` | Rejected transaction |
| 1200 | `REQUEST_SIGNATURE_INVALID` | Invalid signature |
| 1400 | `CARD_STORAGE_ERROR` | Card storage error |
| 1500 | `STORED_CARD_NOT_FOUND_2` | Stored card not found |
| 1529 | `INTERNAL_ERROR` | SimplePay internal error |
| 1600 | `INVALID_EXTERNAL_ID` | Invalid external identifier |
| 1650 | `TRANSACTION_EXISTS_NOT_RESTARTABLE` | Transaction already exists (and is not marked as restartable) |
| 1800 | `INVALID_STORED_CARD_AMOUNT` | Invalid amount for stored card |
| 1900 | `INTERNAL_ERROR_3` | Internal error |
| 2999 | `INTERNAL_ERROR_2` | SimplePay internal error |

### Payment & Card Errors (2xxx)

| Code | Constant | Description |
|------|------|-------------|
| 2000 | `CURRENCY_NOT_VALID` | Invalid currency |
| 2001 | `SIMPLE_APP_UNAVAILABLE` | Simple app temporarily unavailable |
| 2003 | `INVALID_PASSWORD` | Invalid password |
| 2004 | `GENERAL_ERROR_2` | General error |
| 2006 | `MERCHANT_NOT_FOUND` | Merchant not found |
| 2007 | `INVALID_CART_DATA` | Invalid cart data |
| 2008 | `INVALID_EMAIL` | Invalid email address |
| 2010 | `INVALID_TRANSACTION_ID` | Invalid transaction ID |
| 2013 | `INSUFFICIENT_FUNDS` | Insufficient funds on card |
| 2014 | `PASSWORD_REQUIRED` | Password required for payment |
| 2016 | `PAYMENT_CANCELLED_BY_USER` | Payment cancelled by user |
| 2019 | `ACQUIRER_TIMEOUT` | Acquirer communication timeout |
| 2020 | `ACQUIRER_ERROR` | Acquirer bank error |
| 2021 | `INTERACTIVE_3DS_REQUIRED` | Card issuer requires interactive 3DS verification |
| 2022 | `REFUND_BEFORE_AUTHORIZATION` | Refund requested before the authorization was completed |
| 2023 | `REPEATED_3DS_FAILED` | Repeated 3DS verification also failed |
| 2030 | `CARD_NOT_DELETABLE_OR_INVALID_AMOUNT` | Card not deletable (positive balance) / Invalid amount |
| 2040 | `INVALID_CURRENCY` | Invalid currency |
| 2063 | `CARD_INACTIVE` | Card inactive |
| 2064 | `INVALID_CARD_DATA` | Invalid card data |
| 2065 | `CARD_REVOCATION_REQUIRED` | Card must be revoked / card does not exist |
| 2066 | `CARD_NOT_CHARGEABLE_OR_LIMIT_EXCEEDED` | Card not chargeable / limit exceeded |
| 2068 | `CARD_DATA_ERROR_OR_NOT_EXIST` | Card data error / card does not exist |
| 2070 | `CARD_TYPE_NOT_ALLOWED` | Card type not allowed or not recognized |
| 2071 | `INVALID_CARD_DATA_OR_NOT_EXIST` | Invalid card data / card does not exist |
| 2072 | `INVALID_CARD_DATA_CHECK_REQUIRED` | Invalid card data, verification required |
| 2073 | `INVALID_CARD_DATA_CHECK_REQUIRED_2` | Invalid card data, verification required |
| 2074 | `CARDHOLDER_NAME_TOO_LONG` | Cardholder name exceeds 32 characters |
| 2077 | `INVALID_CVC` | Invalid CVC |
| 2078 | `GENERAL_CARD_ERROR` | General error, card issuer does not disclose the reason |
| 2079 | `ACQUIRER_NOT_AVAILABLE` | Acquirer bank not available for routing |
| 2121 | `INVALID_RECURRING_AMOUNT` | Invalid recurring amount |
| 2130 | `INVALID_INPUT_CODE` | Invalid input code |
| 2131 | `INVALID_ADDRESS` | Invalid address |
| 2132 | `INVALID_BIRTH_DATE` | Invalid birth date |

### 3DS Errors (3xxx)

| Code | Constant | Description |
|------|------|-------------|
| 3000 | `GENERAL_3DS_ERROR` | General 3DS error |
| 3001 | `INVALID_3DS_RESPONSE` | Invalid 3DS response message |
| 3002 | `THREE_DS_PROCESS_ERROR` | 3DS process error |
| 3003 | `THREE_DS_PROCESS_ERROR_2` | 3DS process error |
| 3004 | `THREE_DS_CHALLENGE_REDIRECT` | Redirect during 3DS challenge |
| 3005 | `THREE_DS_INTERACTIVE_AUTH_REQUIRED` | 3DS interactive authentication required |
| 3006 | `THREE_DS_CARD_ASSOCIATION_TIMEOUT` | 3DS error - Card association response missing or delayed |
| 3012 | `THREE_DS_NOT_CAPABLE_CARD` | 3DS error, card not 3DS capable |
| 3013 | `THREE_DS_PROCESS_ERROR_3` | 3DS process error |
| 3101 | `INVALID_3DS_ISSUER_RESPONSE` | Invalid 3DS response from the issuing bank |
| 3102 | `INVALID_3DS_VERSION` | Invalid 3DS version |
| 3103 | `THREE_DS_TEMPORARY_OUTAGE` | Temporary outage during 3DS verification |
| 3201 | `THREE_DS_DATA_MISSING` | Incomplete 3DS data |
| 3202 | `THREE_DS_DATA_ERROR` | Incorrect 3DS data |
| 3203 | `THREE_DS_DATA_FORMAT_ERROR` | 3DS data format error or missing required data |
| 3204 | `THREE_DS_DUPLICATE_DATA` | Duplicate 3DS data |
| 3301 | `THREE_DS_DUPLICATE_ID` | Duplicate 3DS ID |
| 3302 | `THREE_DS_ENCRYPTION_ERROR` | 3DS data with incorrect encryption |
| 3303 | `THREE_DS_INTERNAL_ERROR` | 3DS internal error, invalid 3DS endpoint |
| 3304 | `THREE_DS_INVALID_ISO_CODE` | Incorrect ISO code in the 3DS data |
| 3305 | `THREE_DS_INVALID_TRANSACTION_DATA` | Incorrect transaction data during 3DS verification |
| 3306 | `THREE_DS_INVALID_MCC` | Invalid MCC code configured for the custom VPOS |
| 3307 | `THREE_DS_VERSION_UNDETERMINED` | 3DS version supported by the card cannot be determined |
| 3402 | `THREE_DS_VERIFICATION_TIMEOUT` | 3DS verification process timeout |
| 3403 | `THREE_DS_TEMPORARY_ERROR` | 3DS temporary system error |
| 3404 | `THREE_DS_PERMANENT_ERROR` | 3DS permanent system error |
| 3405 | `THREE_DS_SYSTEM_ERROR` | 3DS system error |
| 3500 | `THREE_DS_ACS_GENERAL_ERROR` | 3DS ACS general error, card issuer side |
| 3501 | `THREE_DS_ACS_CANCELLED_BY_USER` | 3DS ACS - user cancelled interactive authentication |
| 3504 | `THREE_DS_ACS_TIMEOUT` | 3DS ACS timeout, card issuer side |
| 3505 | `THREE_DS_ACS_NO_RESPONSE` | 3DS ACS timeout, no response from card issuer |
| 3506 | `THREE_DS_ACS_TRANSACTION_ERROR` | 3DS ACS transaction error, card issuer side |
| 3507 | `THREE_DS_ACS_UNKNOWN_ERROR` | 3DS ACS unknown error, card issuer side |
| 3508 | `THREE_DS_ACS_COMPONENT_ERROR` | 3DS ACS transaction error in card issuer component |
| 3911 | `THREE_DS_DATA_ERROR_2` | Incorrect 3DS data |
| 3912 | `THREE_DS_DATA_ERROR_3` | Incorrect 3DS data |

### API Errors (5xxx)

#### General API Errors

| Code | Constant | Description |
|------|------|-------------|
| 5000 | `API_GENERAL_ERROR` | General error |
| 5010 | `MERCHANT_ACCOUNT_NOT_FOUND` | Merchant account not found |
| 5011 | `TRANSACTION_NOT_FOUND` | Transaction not found |
| 5012 | `MERCHANT_ACCOUNT_MISMATCH` | Merchant account mismatch |
| 5013 | `TRANSACTION_ALREADY_EXISTS` | Transaction already exists |
| 5014 | `INVALID_TRANSACTION_TYPE` | Invalid transaction type |
| 5015 | `TRANSACTION_IN_PAYMENT` | Transaction is in payment |
| 5016 | `TRANSACTION_TIMEOUT` | Transaction timeout |
| 5017 | `TRANSACTION_ABORTED` | Transaction aborted |
| 5018 | `TRANSACTION_ALREADY_PAID` | Transaction already paid |
| 5019 | `INVALID_TRANSACTION_IDENTIFIER` | Invalid transaction identifier |
| 5020 | `ORIGINAL_TOTAL_CHECK_FAILED` | Original transaction total check failed |
| 5021 | `TRANSACTION_ALREADY_FINISHED` | Transaction already finished |
| 5022 | `TRANSACTION_INVALID_STATE` | Transaction not in expected state for the request |
| 5023 | `UNKNOWN_CURRENCY` | Unknown / invalid account currency |
| 5024 | `INVALID_EMAIL_ADDRESS` | Invalid email address |
| 5025 | `INVALID_NAME` | Invalid name |
| 5026 | `TRANSACTION_BLOCKED_BY_FRAUD` | Transaction blocked (failed fraud check) |
| 5027 | `TRANSACTION_LOCK_ERROR` | Transaction lock error |
| 5028 | `TRANSACTION_NOT_RECONCILED` | Transaction not reconciled |
| 5029 | `TRANSACTION_NOT_REFUNDED` | Transaction not yet refunded |
| 5030 | `OPERATION_NOT_ALLOWED` | Operation not allowed |
| 5033 | `REFUND_CANCEL_NOT_ALLOWED` | Refund transaction cancellation not allowed |

#### Stored Card & Recurring Errors

| Code | Constant | Description |
|------|------|-------------|
| 5040 | `STORED_CARD_NOT_FOUND` | Stored card not found |
| 5041 | `STORED_CARD_EXPIRED` | Stored card expired |
| 5042 | `STORED_CARD_DEACTIVATED` | Stored card deactivated |
| 5043 | `PHANTOM_STORED_CARD` | Phantom stored card |
| 5044 | `RECURRING_NOT_ENABLED` | Recurring not enabled |
| 5045 | `RECURRING_REMOTE_ID_REQUIRED` | Remote ID required for recurring registration |
| 5046 | `RECURRING_IDTS_REQUIRED` | IDTS required for recurring registration |
| 5047 | `RECURRING_DUPLICATE_IDTS` | Duplicate IDTS |
| 5048 | `RECURRING_UNTIL_REQUIRED` | Recurring until required |
| 5049 | `RECURRING_UNTIL_MISMATCH` | Recurring until mismatch |
| 5071 | `STORED_CARD_INVALID_LENGTH` | Stored card invalid length |
| 5072 | `STORED_CARD_INVALID_OPERATION` | Stored card invalid operation |
| 5080 | `ORIGINAL_ID_MISMATCH_ON_RECURRING` | Original ID mismatch on recurring registration |
| 5081 | `RECURRING_TOKEN_NOT_FOUND` | Recurring token not found |
| 5082 | `RECURRING_TOKEN_IN_USE` | Recurring token in use |
| 5083 | `TOKEN_TIMES_REQUIRED` | Token times required |
| 5084 | `TOKEN_TIMES_TOO_LARGE` | Token times too large |
| 5085 | `TOKEN_UNTIL_REQUIRED` | Token until required |
| 5086 | `TOKEN_UNTIL_TOO_LARGE` | Token until too large |
| 5087 | `TOKEN_MAX_AMOUNT_REQUIRED` | Token maxAmount required |
| 5088 | `TOKEN_MAX_AMOUNT_TOO_LARGE` | Token maxAmount too large |
| 5089 | `RECURRING_AND_ONECLICK_CONFLICT` | Recurring and oneclick registration cannot start simultaneously |
| 5090 | `RECURRING_TOKEN_REQUIRED` | Recurring token required |
| 5091 | `RECURRING_TOKEN_INACTIVE` | Recurring token inactive |
| 5092 | `RECURRING_TOKEN_EXPIRED` | Recurring token expired |
| 5093 | `RECURRING_ACCOUNT_MISMATCH` | Recurring account mismatch |
| 5094 | `INVALID_TIMEOUT_DEFINITION` | Invalid timeout definition |
| 5095 | `PRESELECTED_METHOD_REQUIRED` | Pre-selected payment method required |
| 5096 | `EAM_NOT_ENABLED` | EAM not enabled |
| 5097 | `INVALID_EAM_TYPE` | Invalid EAM type |

#### Validation Errors

| Code | Constant | Description |
|------|------|-------------|
| 5050 | `INVALID_PAYMENT_METHOD` | Invalid payment method |
| 5051 | `INVALID_REFERENCE_NUMBER` | Invalid reference number |
| 5052 | `INVALID_EXTERNAL_REFERENCE` | Invalid external reference |
| 5053 | `INVALID_TIMESTAMP` | Invalid timestamp |
| 5054 | `INVALID_BILLING_FIRST_NAME` | Invalid billing first name |
| 5055 | `INVALID_BILLING_LAST_NAME` | Invalid billing last name |
| 5056 | `INVALID_BILLING_EMAIL` | Invalid billing email |
| 5057 | `INVALID_BILLING_PHONE` | Invalid billing phone |
| 5058 | `INVALID_BILLING_ADDRESS` | Invalid billing address |
| 5059 | `INVALID_BILLING_CITY` | Invalid billing city |
| 5060 | `INVALID_SHIPPING_FIRST_NAME` | Invalid shipping first name |
| 5061 | `INVALID_SHIPPING_LAST_NAME` | Invalid shipping last name |
| 5062 | `INVALID_SHIPPING_PHONE` | Invalid shipping phone |
| 5063 | `INVALID_SHIPPING_ADDRESS` | Invalid shipping address |
| 5064 | `INVALID_SHIPPING_CITY` | Invalid shipping city |
| 5065 | `INVALID_AMOUNT` | Invalid amount |
| 5066 | `INVALID_CURRENCY_CODE` | Invalid currency code |
| 5067 | `MISSING_BILLING_EMAIL` | Required billing email missing |
| 5068 | `INVALID_SHIPPING_EMAIL` | Invalid shipping email |
| 5069 | `MAX_AMOUNT_EXCEEDED` | Maximum allowed amount exceeded |
| 5070 | `DIRECT_PAYMENT_CREATION_ERROR` | Error creating new direct payment |

#### Signature & Request Errors

| Code | Constant | Description |
|------|------|-------------|
| 5100 | `INVALID_SIGNATURE` | Invalid signature |
| 5101 | `MISSING_ORDER_REF` | Missing order reference |
| 5102 | `MISSING_ORDER_AMOUNT` | Missing order amount |
| 5103 | `MISSING_ORDER_CURRENCY` | Missing order currency |
| 5104 | `MISSING_DATE` | Missing date |
| 5105 | `CONFIRMATION_ERROR` | Confirmation error |
| 5106 | `INVALID_REFUND_AMOUNT` | Invalid refund amount |
| 5110 | `INVALID_REFUND_TOTAL` | Invalid refund total |
| 5111 | `ORDER_REF_OR_TRANSACTION_ID_REQUIRED` | Either orderRef or transactionId is required |
| 5113 | `SDK_VERSION_REQUIRED` | sdkVersion is required |
| 5150 | `MISSING_IOS_MERCHANT_ID` | Missing iOS merchant ID |
| 5151 | `MISSING_EXTERNAL_REFERENCE` | Missing external reference |
| 5199 | `INVALID_CARD_DETAILS` | Invalid card details |

#### Invoice & Product Errors

| Code | Constant | Description |
|------|------|-------------|
| 5200 | `INVALID_INVOICE` | Invalid invoice |
| 5201 | `MISSING_MERCHANT_ID` | Missing merchant account ID |
| 5202 | `ACCESS_DENIED` | Access denied |
| 5203 | `INVALID_DATA` | Invalid data |
| 5204 | `INVALID_PRODUCT_CODE` | Invalid product code |
| 5205 | `INVALID_PRODUCT_NAME` | Invalid product name |
| 5206 | `INVALID_PRODUCT_INFO` | Invalid product information |
| 5207 | `INVALID_PRODUCT_PRICE` | Invalid product price |
| 5208 | `INVALID_VAT_VALUE` | Invalid VAT value |
| 5209 | `INVALID_QUANTITY` | Invalid quantity |
| 5210 | `INVALID_PRODUCT_VARIANT` | Invalid product variant |
| 5211 | `INVALID_PRODUCT_GROUP` | Invalid product group |
| 5212 | `INVALID_PRICE` | Invalid price |
| 5213 | `MISSING_ORDER_REF_FIELD` | Missing merchant transaction ID |
| 5214 | `INVALID_DATE` | Invalid date |
| 5215 | `INVALID_DISCOUNT` | Invalid discount |
| 5216 | `INVALID_SHIPPING_AMOUNT` | Invalid shipping amount |
| 5217 | `INVALID_METHOD` | Invalid method |
| 5218 | `INVALID_REDIRECT_URL` | Invalid redirect URL |
| 5219 | `MISSING_OR_INVALID_CUSTOMER_EMAIL` | Email missing or not in email format |
| 5220 | `INVALID_LANGUAGE` | Invalid transaction language |
| 5221 | `INVALID_DISCOUNT_FORMAT` | Invalid discount format |
| 5222 | `INVALID_SHIPPING_FORMAT` | Invalid shipping format |
| 5223 | `INVALID_OR_MISSING_CURRENCY` | Invalid or missing transaction currency |
| 5224 | `INVALID_TIME_LIMIT` | Invalid time limit |
| 5225 | `INVALID_WIRE_TRANSFER_TIME_LIMIT` | Invalid wire transfer time limit |
| 5226 | `INVALID_COMMUNICATION_STATE` | Invalid communication state |
| 5227 | `INVALID_TIMEOUT_SPEC` | Invalid timeout specification |
| 5228 | `REFUND_LIMIT_EXCEEDED` | Refund limit exceeded |
| 5229 | `REFUND_DEADLINE_EXPIRED` | Refund deadline expired |
| 5230 | `REFUND_NOT_ALLOWED` | Refund not allowed |

#### Transaction Management Errors

| Code | Constant | Description |
|------|------|-------------|
| 5301 | `USER_REDIRECT_REQUIRED` | User redirect required |
| 5302 | `INVALID_REQUEST_SIGNATURE` | Invalid signature in incoming request |
| 5303 | `INVALID_REQUEST_SIGNATURE_2` | Invalid signature in incoming request |
| 5304 | `TIMEOUT_FAILED_CALL` | Call failed due to timeout |
| 5305 | `FAILED_TRANSACTION_SEND` | Failed to send transaction to acquirer |
| 5306 | `FAILED_TRANSACTION_CREATION` | Failed transaction creation |
| 5307 | `CURRENCY_MISMATCH` | Request currency does not match account currency |
| 5308 | `TWO_STEP_NOT_ENABLED` | Two-step transaction not enabled on merchant account |
| 5309 | `MISSING_INVOICE_NAME` | Missing invoice recipient name |
| 5310 | `MISSING_INVOICE_CITY` | Invoice city is required |
| 5311 | `MISSING_INVOICE_ZIP` | Invoice zip code is required |
| 5312 | `MISSING_INVOICE_ADDRESS` | Invoice address first line is required |
| 5313 | `MISSING_ITEM_TITLE` | Item title is required |
| 5314 | `MISSING_ITEM_PRICE` | Item unit price is required |
| 5315 | `MISSING_ITEM_QUANTITY` | Item quantity is required |
| 5316 | `MISSING_SHIPPING_NAME` | Shipping recipient name is required |
| 5317 | `MISSING_SHIPPING_CITY` | Shipping city is required |
| 5318 | `MISSING_SHIPPING_ZIP` | Shipping zip code is required |
| 5319 | `MISSING_SHIPPING_ADDRESS` | Shipping address first line is required |
| 5320 | `MISSING_SDK_VERSION` | sdkVersion is required |
| 5321 | `INVALID_JSON_FORMAT` | Format error / invalid JSON string |
| 5322 | `INVALID_COUNTRY` | Invalid country |
| 5323 | `INVALID_FINISH_AMOUNT` | Invalid finish amount |
| 5324 | `ITEMS_OR_TOTAL_REQUIRED` | Items list or transaction total required |
| 5325 | `INVALID_URL` | Invalid URL |
| 5326 | `MISSING_CARD_ID` | Missing cardId |
| 5327 | `MAX_ORDER_REFS_EXCEEDED` | Maximum number of query orderRefs exceeded |
| 5328 | `MAX_TRANSACTION_IDS_EXCEEDED` | Maximum number of query transaction IDs exceeded |
| 5329 | `QUERY_FROM_AFTER_UNTIL` | Query from must precede until |
| 5330 | `QUERY_FROM_AND_UNTIL_REQUIRED` | Query from and until must be provided together |
| 5331 | `INVALID_TRANSACTION_SOURCE` | Invalid transaction source |
| 5332 | `TRANSACTION_ID_AND_TARGET_REQUIRED` | Transaction ID and target required |
| 5333 | `MISSING_TRANSACTION_ID` | Missing transaction ID |
| 5334 | `CARD_DATA_REQUIRED` | Card data required |
| 5335 | `CARD_BIN_REQUIRED` | Card BIN required |
| 5336 | `ANTI_FRAUD_HASH_REQUIRED` | Anti-fraud hash required |
| 5337 | `DATA_SERIALIZATION_ERROR` | Error serializing complex data to text |
| 5338 | `ACQUIRER_TRANSACTION_ID_REQUIRED` | Acquirer transaction ID required |
| 5339 | `QUERY_DATE_OR_IDS_REQUIRED` | Query requires start period or identifiers |
| 5340 | `TRANSACTION_NOT_WALLET_BOUND` | Transaction not bound to wallet |
| 5341 | `PARTNER_OPTION_REQUIRED` | Partner option required |
| 5342 | `PARTNER_ACCOUNTS_REQUIRED` | Partner accounts required |
| 5343 | `INVALID_TRANSACTION_STATUS` | Invalid transaction status |
| 5344 | `INVALID_TRANSACTION_STATUS_2` | Invalid transaction status |
| 5345 | `VAT_AMOUNT_BELOW_ZERO` | VAT amount below zero |
| 5346 | `INVALID_TRANSACTION_MODE` | Invalid transaction mode |
| 5347 | `INVALID_INSTALLMENT_PLAN` | Invalid installment plan |
| 5348 | `JWT_REQUIRED` | JWT required |
| 5349 | `TRANSACTION_NOT_ALLOWED_ON_ACCOUNT` | Transaction not allowed on settlement account |
| 5350 | `INVALID_EMAIL_FORMAT` | Invalid email format |
| 5351 | `INVALID_DAY` | Invalid day |
| 5352 | `SIMPLE_BUSINESS_ACCOUNT_ERROR` | Simple business account error / account does not exist |
| 5353 | `INVALID_START_END_PARAMS` | Invalid start and end parameters |
| 5354 | `INVALID_DEVICE_ID` | Invalid device ID |
| 5355 | `NOT_SOFT_POS_ACCOUNT` | Not a SoftPOS account |
| 5356 | `INVALID_TEMPLATE` | Invalid template |
| 5357 | `INVALID_ORDER_REF_FORMAT` | Invalid order reference format |
| 5358 | `INVALID_PERIOD` | Invalid period |
| 5359 | `SOFT_POS_NOT_AVAILABLE` | SoftPOS not available |
| 5360 | `REMOTE_ASSIGNMENT_FAILED` | Remote transaction assignment failed |
| 5361 | `REMOTE_DELETION_FAILED` | Remote transaction deletion failed |
| 5362 | `REMOTE_EXPIRATION_FAILED` | Remote transaction expiration setting failed |
| 5363 | `ORIGINAL_TRANSACTION_REQUIRED` | Original transaction required |
| 5364 | `INVALID_ADDITIONAL_INFO` | Invalid additional information |
| 5365 | `PARTNER_ID_REQUIRED` | Partner ID required |
| 5366 | `INVALID_EAM_STATUS` | Invalid EAM status |
| 5367 | `PAYMENT_REFERENCE_REQUIRED` | Payment reference required |
| 5368 | `DEBTOR_BIC_REQUIRED` | Debtor bank BIC code required |
| 5369 | `END_TO_END_ID_REQUIRED` | End-to-end ID required |
| 5370 | `INVALID_ITEM_PRICE` | Invalid item price |
| 5371 | `INVALID_ITEM_QUANTITY` | Invalid item quantity |
| 5372 | `AMOUNT_PAID_TO_MERCHANT` | Amount paid to merchant |
| 5373 | `APPLE_PAY_NOT_ENABLED` | Apple Pay not enabled |
| 5380 | `EMAIL_PARAMS_REQUIRED` | Email parameters required |
| 5381 | `EMAIL_TYPE_REQUIRED` | Email type required |
| 5382 | `CUSTOMER_EMAIL_REQUIRED` | Customer email required |

#### Security & Session Errors

| Code | Constant | Description |
|------|------|-------------|
| 5401 | `INVALID_SALT_LENGTH` | Invalid salt, not 32-64 characters long |
| 5402 | `TRANSACTION_BASE_REQUIRED` | Transaction base required |
| 5403 | `SIMPLE_TRANSACTION_IN_PAYMENT` | Simple transaction in payment |
| 5404 | `INVALID_TRANSACTION_STATE` | Invalid transaction state |
| 5405 | `TRANSACTION_NOT_IN_CDE_SESSION` | Transaction not in CDE session |
| 5413 | `WIRE_TRANSACTION_CREATED` | Wire transfer transaction created |

#### Browser Data (3DS)

| Code | Constant | Description |
|------|------|-------------|
| 5501 | `BROWSER_ACCEPT_REQUIRED` | Browser accept header required |
| 5502 | `BROWSER_AGENT_REQUIRED` | Browser user agent required |
| 5503 | `BROWSER_IP_REQUIRED` | Browser IP required |
| 5504 | `BROWSER_JAVA_REQUIRED` | Browser Java enabled required |
| 5505 | `BROWSER_LANGUAGE_REQUIRED` | Browser language required |
| 5506 | `BROWSER_COLOR_REQUIRED` | Browser color depth required |
| 5507 | `BROWSER_HEIGHT_REQUIRED` | Browser height required |
| 5508 | `BROWSER_WIDTH_REQUIRED` | Browser width required |
| 5509 | `BROWSER_TZ_REQUIRED` | Browser timezone required |
| 5511 | `INVALID_BROWSER_ACCEPT` | Invalid browser accept |
| 5512 | `INVALID_BROWSER_AGENT` | Invalid browser agent |
| 5513 | `INVALID_BROWSER_IP` | Invalid browser IP address |
| 5514 | `INVALID_BROWSER_JAVA` | Invalid browser java |
| 5515 | `INVALID_BROWSER_LANGUAGE` | Invalid browser language |
| 5516 | `INVALID_BROWSER_COLOR` | Invalid browser color |
| 5517 | `INVALID_BROWSER_HEIGHT` | Invalid browser height |
| 5518 | `INVALID_BROWSER_WIDTH` | Invalid browser width |
| 5519 | `INVALID_BROWSER_TZ` | Invalid browser timezone |
| 5530 | `INVALID_TYPE` | Invalid type |
| 5555 | `RAVEN_CALL_ERROR` | Raven call error |

#### SoftPOS & Device Errors

| Code | Constant | Description |
|------|------|-------------|
| 5601 | `INVALID_IDENTIFICATION_CODE` | Invalid identification code |
| 5602 | `INVALID_MESSAGE` | Invalid message |
| 5603 | `INVALID_TRANSACTION_SITUATION` | Invalid transaction situation |
| 5604 | `INVALID_RETAIL_DATA` | Invalid retail data |
| 5605 | `INVALID_DEVICE` | Invalid device |
| 5606 | `INVALID_ACCOUNT_ID` | Invalid account ID |
| 5607 | `INVALID_CUSTOMER_DATA` | Invalid customer data |
| 5608 | `INVALID_VERIFICATION_CODE` | Invalid verification code |

#### Installment Errors

| Code | Constant | Description |
|------|------|-------------|
| 5700 | `MISSING_AUTH_COMMUNICATION` | Missing successful authentication communication |
| 5701 | `RECOMMENDATION_ALREADY_SENT` | Recommendation already sent |
| 5702 | `MISSING_INSTALLMENT_DATA` | Missing installment data |
| 5703 | `INVALID_OPTION_INDEX` | Invalid option index |
| 5704 | `DOMAIN_SELECTION_NOT_AVAILABLE` | Domain selection not available |
| 5705 | `FULL_AMOUNT_PAYMENT_NOT_AVAILABLE` | Full amount payment not available |
| 5706 | `ACQUIRING_CALL_ERROR` | Acquiring call error |
| 5707 | `INSTALLMENT_DATA_PARSE_ERROR` | Installment data parse error |
| 5708 | `INVALID_INSTALLMENT_NUMBER` | Invalid installment number |
| 5709 | `MISSING_INSTALLMENT_OPTION` | Missing installment option |
| 5710 | `MISSING_RECOMMENDATION_COMMUNICATION` | Missing successful recommendation communication |
| 5711 | `SETTLEMENT_ACCOUNT_ID_REQUIRED` | Settlement account ID required |
| 5712 | `SERIES_SIZE_REQUIRED` | Series size required |

#### Card & API Version Errors

| Code | Constant | Description |
|------|------|-------------|
| 5812 | `INVALID_CARD_TYPE` | Invalid card type |
| 5813 | `CARD_TRANSACTION_REJECTED` | Card / transaction rejected |
| 5814 | `API_V1_DISABLED` | API v1 is disabled |

#### Mobile Application Errors

| Code | Constant | Description |
|------|------|-------------|
| 5900 | `INVALID_APP_PLATFORM` | Invalid application platform |
| 5901 | `INVALID_TIMESTAMP_APP` | Invalid timestamp |
| 5902 | `MOBILE_APP_NOT_FOUND` | Mobile application not found |
| 5903 | `DEEPLINK_DATA_NOT_FOUND` | Deeplink data package not found |
| 5904 | `PLATFORM_OR_INTERNAL_IDS_REQUIRED` | Platform or internal IDs required |
| 5905 | `RETURN_URLS_REQUIRED` | Return URLs required |
| 5906 | `MULTIPLE_RETURN_URLS` | Multiple return URLs provided |

### RTP Errors (6xxx)

| Code | Constant | Description |
|------|------|-------------|
| 6100 | `RTP_NOT_ENABLED` | RTP not enabled |
| 6101 | `RTP_INVALID_BATCH_REF` | Invalid batch reference |
| 6102 | `RTP_INVALID_ORDER_REF` | Invalid order reference |
| 6103 | `RTP_INVALID_TOTAL` | Invalid total amount |
| 6104 | `RTP_INVALID_CURRENCY` | Invalid currency |
| 6105 | `RTP_CUSTOMER_REQUIRED` | Customer required |
| 6106 | `RTP_EMAIL_OR_ACCOUNT_REQUIRED` | Customer email or bank account required |
| 6107 | `RTP_INVALID_EMAIL` | Invalid customer email |
| 6108 | `RTP_INVALID_ACCOUNT_NUMBER` | Invalid customer bank account number |
| 6109 | `RTP_INVALID_RECURRING_TIMES` | Invalid recurring times |
| 6110 | `RTP_RECURRING_UNTIL_REQUIRED` | Recurring until required |
| 6111 | `RTP_RECURRING_UNTIL_EXCEEDED` | Recurring until exceeded |
| 6112 | `RTP_INVALID_RECURRING_DAY` | Invalid recurring day |
| 6113 | `RTP_INVALID_RECURRING_INTERVAL` | Invalid recurring interval |
| 6114 | `RTP_EMPTY_PAYMENTS` | Empty payments |
| 6115 | `RTP_INVALID_PAYMENT_RESULT` | Invalid payment result |
| 6116 | `RTP_INVALID_MERCHANT` | Invalid merchant |
| 6117 | `RTP_SDK_VERSION_REQUIRED` | SDK version required |
| 6118 | `RTP_TRANSACTION_ALREADY_EXISTS` | Transaction already exists |
| 6119 | `RTP_INVALID_LANGUAGE` | Invalid language |
| 6120 | `RTP_INVALID_TRANSACTION_STATE` | Invalid transaction state |
| 6121 | `RTP_INVALID_BATCH_OR_ORDER_REF` | Invalid batch or order reference |
| 6122 | `RTP_INVALID_QUERY_PARAMS` | Invalid query parameters |
| 6123 | `RTP_ORDER_ID_SIZE_EXCEEDED` | Order ID size exceeded |
| 6124 | `RTP_FROM_AFTER_UNTIL` | From date is after until date |
| 6125 | `RTP_FROM_AND_UNTIL_REQUIRED` | From and until dates required together |
| 6126 | `RTP_MISSING_RTP_ID` | Missing RTP ID |
| 6127 | `RTP_INVALID_STATE` | Invalid state |
| 6128 | `RTP_INVALID_DEADLINE` | Invalid deadline |
| 6129 | `RTP_ORDER_REF_OR_TRANSACTION_ID_REQUIRED` | Order reference or transaction ID required for query |
| 6130 | `RTP_GIRO_ERROR` | Giro error |
| 6131 | `RTP_TRANSACTION_NOT_FOUND` | Transaction does not exist |
| 6132 | `RTP_CUSTOMER_OR_ACCOUNT_REQUIRED` | Customer or bank account required |
| 6133 | `RTP_COMMENT_TOO_LONG` | Comment too long |
| 6134 | `RTP_ACCOUNT_ALREADY_SET` | Bank account already set |
| 6135 | `RTP_TRANSACTION_COUNT_EXCEEDED` | Transaction count exceeded |
| 6136 | `RTP_EMPTY_PAYMENT_AMOUNT` | Empty payment amount for RTP |

#### RTP Statuses

| Code | Constant | Description |
|------|------|-------------|
| 6140 | `RTP_TRANSACTION_INIT` | Transaction initialization |
| 6141 | `RTP_WAITING_FOR_ACCOUNT_DATA` | Waiting for bank account data |
| 6142 | `RTP_READY_TO_SEND` | Transaction ready to send |
| 6143 | `RTP_TRANSACTION_SENT` | Transaction sent |
| 6144 | `RTP_TRANSACTION_RECEIVED` | Transaction received |
| 6145 | `RTP_TRANSACTION_ACCEPTED` | Transaction accepted |
| 6146 | `RTP_TRANSACTION_REJECTED` | Transaction rejected |
| 6147 | `RTP_TRANSACTION_EXPIRED` | Transaction expired |
| 6148 | `RTP_TRANSACTION_REVERSED` | Transaction reversed |
| 6149 | `RTP_TRANSACTION_FAILED` | Transaction failed |
| 6150 | `RTP_TRANSACTION_IMMUTABLE` | Immutable transaction |
| 6151 | `RTP_TRANSACTION_PAID` | Transaction paid |
| 6153 | `RTP_TRANSACTION_NOT_FOUND_2` | Transaction not found |
| 6154 | `RTP_TRANSACTION_FINAL_STATE` | Transaction in final state |
| 6155 | `RTP_INVALID_PARTNER_ACCOUNT` | Invalid partner bank account |
| 6156 | `RTP_REVERSAL_IN_PROGRESS` | Reversal in progress |
| 6157 | `RTP_TRANSACTIONS_REQUIRED` | Transactions required |
| 6999 | `RTP_GENERAL_ERROR` | General RTP error |

### Settlement Errors (7xxx)

| Code | Constant | Description |
|------|------|-------------|
| 7100 | `SETTLEMENT_MERCHANT_NOT_FOUND` | Merchant not found |
| 7999 | `SETTLEMENT_GENERAL_ERROR` | General error |
