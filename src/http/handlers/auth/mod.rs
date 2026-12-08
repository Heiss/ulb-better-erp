//! Sign-in, sign-out and the identity provider's callback
//! (okf/architecture/identity.md).

pub mod login;
pub mod logout;
pub mod oidc;

/// The one message for every refused password sign-in, so the answer does
/// not tell whether an address has an account (I5).
pub const FAILED: &str = "Anmeldung fehlgeschlagen. Bitte E-Mail-Adresse und Passwort prüfen.";
