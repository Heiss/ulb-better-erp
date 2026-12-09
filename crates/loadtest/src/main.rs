//! `ulb-load`: runs the load test against a running instance and prints the
//! report (okf/ops/load-test.md). Exit code 0 passed, 1 failed the
//! thresholds, 2 could not run. The logic is in `ulb_load::cli`.

use std::io::Write as _;
use std::process::ExitCode;

use clap::Parser;
use ulb_load::cli::{Args, run};

#[tokio::main]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(report) => {
            let _ = std::io::stdout().write_all(report.markdown().as_bytes());
            if report.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(problem) => {
            let _ = writeln!(std::io::stderr(), "ulb-load: {problem}");
            ExitCode::from(2)
        }
    }
}
