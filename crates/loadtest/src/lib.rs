//! Load test of the platform (issue #184, okf/ops/load-test.md).
//!
//! Virtual users sign in with local load accounts (`load:accounts`), run
//! the setup steps of every scenario file once and then steps picked by
//! weight, with a pause between them. The report gives throughput, p50,
//! p95, p99 and the error rate per step and in total, and a verdict
//! against the thresholds.

pub mod cli;
pub mod cookies;
pub mod report;
pub mod rng;
pub mod runner;
pub mod scenario;
pub mod stats;
