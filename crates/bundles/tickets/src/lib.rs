//! Bundle `tickets` (#48, TKT-01 to TKT-05, TKT-09, TKT-10, TKT-12,
//! BRD-06): the platform's own ticket store (R3), fed by the portal and by
//! mail (`okf/architecture/tickets.md`).

pub mod handling;
pub mod routing;
pub mod rules;
pub mod text_blocks;
