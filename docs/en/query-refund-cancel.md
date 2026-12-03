# Query, refund and cancel

Work with a transaction after it started: read it, finish a two-step payment, refund it, or cancel it.

`query`, `status` and `cancel` take the transaction's SimplePay identifier (a number) or your order reference (text).

## Query a transaction

`query()` reads a transaction with its details.

```rust
use netipar_simplepay::{Currency, Error, PaymentStatus, SimplePay};

pub async fn is_paid(simplepay: &SimplePay, transaction_id: u64) -> Result<bool, Error> {
    let transaction = simplepay.payment().query(Currency::Huf, transaction_id).await?;

    Ok(transaction.status == PaymentStatus::Finished)
}
```

The response has the `transaction_id`, the `order_ref`, the `status`, the `total`, the `currency`, the `merchant`, and when SimplePay sends them: `remaining_total` (what is left after refunds), `payment_date`, `finish_date` and `method` (such as `CARD`).

A query that finds no transaction fails with `Error::TransactionNotFound`.

## Check the status of a transaction

`status()` reads only the current status of one transaction. It is lighter than `query()`, so use it when you poll, and `query()` when you need the amounts, the dates or the payment method.

```rust
use netipar_simplepay::{Currency, Error, PaymentStatus, SimplePay};

pub async fn poll(simplepay: &SimplePay) -> Result<(), Error> {
    let status = simplepay.payment().status(Currency::Huf, "ORDER-123").await?;

    if status.end_state && status.status == PaymentStatus::Finished {
        // Fulfil the order.
    }

    Ok(())
}
```

`end_state` is `true` when the status is final and won't change any more.

## Finish a two-step payment

A payment started with `.two_step(true)` only reserves its amount. `finish()` charges all or part of it; SimplePay releases the rest.

```rust
use netipar_simplepay::{Currency, Error, FinishRequest, FinishResponse, SimplePay};

pub async fn capture(simplepay: &SimplePay, transaction_id: u64) -> Result<FinishResponse, Error> {
    // Charges 20 000 of the 25 400 forints the payment reserved.
    let request = FinishRequest::new(Currency::Huf, transaction_id, "ORDER-123", 20_000, 25_400);

    simplepay.payment().finish(&request).await
}
```

The arguments are the currency, the transaction identifier, the order reference, the amount to charge, and the amount the payment reserved. The response's `total` is the amount charged.

An amount of `0` charges nothing and releases the whole reservation.

## Refund a transaction

`refund()` gives back all or part of a payment. Several partial refunds can follow each other until they reach the amount paid.

```rust
use netipar_simplepay::{Currency, Error, RefundRequest, SimplePay};

pub async fn refund(simplepay: &SimplePay, transaction_id: u64) -> Result<(), Error> {
    let response = simplepay
        .payment()
        .refund(&RefundRequest::new(Currency::Huf, transaction_id, "ORDER-123", 1000))
        .await?;

    println!("{} is left of the payment", response.remaining_total);

    Ok(())
}
```

A two-step payment that is only authorized cannot be refunded: finish it first, or release its reservation by finishing it with an amount of `0`.

## Cancel a transaction

`cancel()` cancels a transaction that is still in the `INIT` status: the customer hasn't started to pay. SimplePay refuses it once the payment is in progress. It returns SimplePay's response as it is, as a `serde_json::Value`.

```rust
use netipar_simplepay::{Currency, Error, SimplePay};

pub async fn cancel(simplepay: &SimplePay) -> Result<(), Error> {
    simplepay.payment().cancel(Currency::Huf, "ORDER-124").await?;

    Ok(())
}
```

## A typical flow

1. Start the payment and store the transaction identifier with the order.
2. Send the customer to the payment page.
3. When the [IPN](ipn-webhook.md) arrives, or a `status()` call shows a final status, fulfil the order.
4. Finish a two-step payment when you ship, or finish it with `0` to release the reservation when you don't.
5. Refund the payment, in whole or in part, when the customer returns the goods.

Every call fails with `netipar_simplepay::Error`; see [Error codes](error-codes.md).
