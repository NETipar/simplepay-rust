//! The routes the package registers: the IPN endpoint SimplePay posts to, and the back URL it
//! sends the customer to.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::container::Inject;
use laravel::prelude::*;

use crate::{
    BackResponse, IpnMessage, IpnReceived, PaymentAuthorized, PaymentCancelled, PaymentFailed,
    PaymentRefunded, PaymentStatus, PaymentSucceeded, PaymentTimedOut, SimplePay, signature, wire,
};

/// `POST /simplepay/ipn`: receives an IPN, the notification SimplePay sends when a transaction's
/// status changes.
///
/// The handler verifies the signature, dispatches [`IpnReceived`] and then the event of the
/// status, and acknowledges the IPN as SimplePay expects: with the body it received, the time of
/// reception added, and a signature.
///
/// An IPN that doesn't verify is answered with `401`. When a listener fails, the handler fails
/// too, so SimplePay sends the IPN again later.
///
/// # Errors
///
/// Returns an error response when the IPN doesn't verify or a listener fails.
pub async fn ipn(simplepay: Inject<SimplePay>, request: Request) -> laravel::Result<Response> {
    let body = request.content().or_abort(400)?;
    let signature = request
        .header("Signature")
        .ok_or_else(|| laravel::abort_with(401, "Missing SimplePay signature"))?;

    let (message, merchant) = simplepay
        .payment()
        .verified_ipn(body, signature)
        .map_err(|error| laravel::abort_with(401, error.to_string()))?;

    dispatch(message).await?;

    let acknowledgement = acknowledge(body, &wire::now());
    let signature = signature::sign(&merchant.secret_key, &acknowledgement);

    Ok(acknowledgement
        .with_header("Content-Type", "application/json")
        .with_header("Signature", signature))
}

/// Dispatches [`IpnReceived`], then the event of the IPN's status, if it has one.
async fn dispatch(ipn: IpnMessage) -> laravel::Result<()> {
    IpnReceived { ipn: ipn.clone() }.dispatch().await?;

    match ipn.status {
        PaymentStatus::Finished => PaymentSucceeded { ipn }.dispatch().await,
        PaymentStatus::Authorized => PaymentAuthorized { ipn }.dispatch().await,
        PaymentStatus::NotAuthorized => PaymentFailed { ipn }.dispatch().await,
        PaymentStatus::Cancelled => PaymentCancelled { ipn }.dispatch().await,
        PaymentStatus::Timeout => PaymentTimedOut { ipn }.dispatch().await,
        PaymentStatus::Refund => PaymentRefunded { ipn }.dispatch().await,
        _ => Ok(()),
    }
}

/// The acknowledgement of an IPN: the JSON object it carried, with `receiveDate` added.
///
/// The fields are kept exactly as they arrived, so the body is edited as text instead of being
/// parsed and written again. `body` is a JSON object: the IPN was read from it.
fn acknowledge(body: &[u8], receive_date: &str) -> String {
    let body = String::from_utf8_lossy(body);
    let fields = body
        .trim_end()
        .strip_suffix('}')
        .unwrap_or(&body)
        .trim_end();
    let separator = if fields.ends_with('{') { "" } else { "," };

    format!(r#"{fields}{separator}"receiveDate":"{receive_date}"}}"#)
}

/// The query parameters SimplePay appends to the back URL.
#[derive(Debug)]
#[laravel::query]
pub struct BackQuery {
    /// The Base64 encoded result of the payment.
    r: String,
    /// The signature of the result.
    s: String,
}

/// `GET /simplepay/back`: where SimplePay sends the customer after the payment page, when a
/// request names this route as its `url`.
///
/// The handler verifies the `r` and `s` query parameters and hands the result to the
/// application's [`BackResponder`], which decides what the customer sees. Parameters that don't
/// verify are answered with `400`.
///
/// # Errors
///
/// Returns an error response when the parameters are missing or don't verify.
pub async fn back(
    Query(query): Query<BackQuery>,
    simplepay: Inject<SimplePay>,
    responder: Inject<BackResponder>,
    request: Request,
) -> laravel::Result<Response> {
    let back = simplepay
        .payment()
        .handle_back(&query.r, &query.s)
        .map_err(|error| laravel::abort_with(400, error.to_string()))?;

    Ok(responder.respond(request, back).await)
}

type Respond =
    dyn Fn(Request, BackResponse) -> Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync;

/// What the customer sees after SimplePay sends them back to the package's back route.
///
/// The package registers one that redirects to `/`. Register your own in `with_services`:
///
/// ```
/// use laravel::prelude::*;
/// use netipar_simplepay::{BackEvent, BackResponder, BackResponse};
///
/// let responder = BackResponder::new(async |_request: Request, back: BackResponse| {
///     match back.event {
///         BackEvent::Success => Redirect::to(format!("/orders/{}/thanks", back.order_ref)),
///         _ => Redirect::to(format!("/orders/{}/retry", back.order_ref)),
///     }
/// });
///
/// let app = Application::configure()
/// #     .replace_env(laravel::config::Env::default())
///     .with_providers(|providers| {
///         providers.add(netipar_simplepay::SimplePayServiceProvider);
///     })
///     .with_services(move |services| {
///         services.instance(responder);
///     })
///     .create();
/// # let _ = app;
/// ```
///
/// The back URL says what happened on the payment page, not whether the money arrived: fulfil
/// the order when the IPN arrives.
#[derive(Clone)]
pub struct BackResponder(Arc<Respond>);

impl BackResponder {
    /// A responder that answers with what `respond` returns for the request and the verified
    /// result.
    pub fn new<F, Fut>(respond: F) -> Self
    where
        F: Fn(Request, BackResponse) -> Fut + Send + Sync + 'static,
        Fut: Future + Send + 'static,
        Fut::Output: IntoResponse,
    {
        Self(Arc::new(move |request, back| {
            let response = respond(request, back);

            Box::pin(async move { response.await.into_response() })
        }))
    }

    /// The response for a customer who arrived back with the given result.
    pub async fn respond(&self, request: Request, back: BackResponse) -> Response {
        (self.0)(request, back).await
    }
}

/// Redirects the customer to `/`.
impl Default for BackResponder {
    fn default() -> Self {
        Self::new(async |_request, _back| Redirect::to("/"))
    }
}

impl fmt::Debug for BackResponder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BackResponder").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::acknowledge;

    #[test]
    fn an_acknowledgement_keeps_the_body_and_adds_the_time_of_reception() {
        assert_eq!(
            acknowledge(
                br#"{"orderRef":"ORD-001", "total":1500.0,"status":"FINISHED"} "#,
                "2026-12-03T12:00:00+00:00"
            ),
            r#"{"orderRef":"ORD-001", "total":1500.0,"status":"FINISHED","receiveDate":"2026-12-03T12:00:00+00:00"}"#
        );
        assert_eq!(
            acknowledge(b"{ }", "2026-12-03T12:00:00+00:00"),
            r#"{"receiveDate":"2026-12-03T12:00:00+00:00"}"#
        );
    }
}
