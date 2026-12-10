//! The EWS adapter of the Exchange port: posts the SOAP requests of
//! `ulb_bundle_mail_gateway::ews` with Laravel's HTTP client (faked in
//! tests) and hands the answer text back. Exchange answers a SOAP fault
//! with status 500, so a 500 with a body is read like a 200.

use std::time::Duration;

use laravel::http::client;
use ulb_bundle_mail_gateway::ews::EwsError;

use super::config::Ews;

/// Seconds one EWS request may take.
pub const TIMEOUT_SECONDS: u64 = 60;

/// Posts `body` to the endpoint and returns the answer's XML.
///
/// # Errors
///
/// `ErrorConnectionFailed` (temporary) when no answer came, `HTTP <code>`
/// for an answer that is no EWS answer (401 for a wrong login).
pub async fn call(ews: &Ews, body: String) -> Result<String, EwsError> {
    let mut request = client::post(&ews.url)
        .header("Accept", "text/xml")
        .timeout(Duration::from_secs(TIMEOUT_SECONDS))
        .body(body, "text/xml; charset=utf-8");
    if let Some((user, password)) = &ews.login {
        request = request.basic_auth(user, password);
    }
    match request.await {
        Ok(response) => {
            let status = response.status().as_u16();
            let text = response.text().into_owned();
            if response.successful() || (status == 500 && text.contains("Envelope")) {
                Ok(text)
            } else {
                Err(EwsError {
                    code: format!("HTTP {status}"),
                    message: text.chars().take(200).collect(),
                })
            }
        }
        Err(error) => Err(EwsError {
            code: "ErrorConnectionFailed".to_owned(),
            message: error.to_string(),
        }),
    }
}
