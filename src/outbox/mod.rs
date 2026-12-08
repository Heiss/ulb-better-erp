//! Outbox of the application: records side effects in the caller's
//! transaction and delivers them as jobs (TKT-06, KAD-08). Declared ahead of
//! its slice (okf/architecture/patterns/central-lists.md); built in issue #14.
