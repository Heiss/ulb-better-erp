//! Bundle `mail-gateway` (#40, slice #41, TKT-11, KAD-08, S3;
//! `okf/architecture/mail-gateway.md`): the platform sends mail over SMTP
//! and reads function mailboxes of the organisation's Exchange through one
//! port (EWS adapter first). This crate holds what needs no framework:
//! addresses, the outgoing mail and its German templates, the parsing and
//! loop check of incoming mail, the EWS request and answer codec, and the
//! calendar entries written through it (#42). The
//! glue (outbox handler, SMTP and HTTP clients, tables, commands) is the
//! application module `app::bundles::mail_gateway`.

pub mod address;
pub mod calendar;
pub mod ews;
pub mod inbound;
pub mod outgoing;
pub mod settings;
pub mod templates;
