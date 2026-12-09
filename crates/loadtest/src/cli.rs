//! The command line of `ulb-load` (okf/ops/load-test.md).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use clap::Parser;

use crate::report::{Report, Setup, Thresholds};
use crate::runner::{self, Config};
use crate::{scenario, stats};

/// Load test: virtual users sign in and run the scenario steps.
#[derive(Debug, Parser)]
#[command(name = "ulb-load", version)]
pub struct Args {
    /// The instance, such as `http://127.0.0.1:8000`.
    #[arg(long, default_value = "http://127.0.0.1:8000")]
    pub base_url: String,
    /// Concurrent virtual users.
    #[arg(long, default_value_t = 2000)]
    pub users: u64,
    /// Seconds over which the users start; not measured.
    #[arg(long, default_value_t = 300.0)]
    pub ramp_up: f64,
    /// Seconds measured after the ramp-up.
    #[arg(long, default_value_t = 600.0)]
    pub duration: f64,
    /// Mean seconds a user pauses between two steps (±50 %).
    #[arg(long, default_value_t = 10.0)]
    pub think: f64,
    /// Seconds before a request counts as timed out.
    #[arg(long, default_value_t = 30.0)]
    pub timeout: f64,
    /// Seed of the step choice and the pauses.
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
    /// Id of the run, used in written names; default: the Unix time.
    #[arg(long)]
    pub run: Option<String>,
    /// Prefix of the load accounts (`load:accounts --prefix`).
    #[arg(long, default_value = "load")]
    pub accounts_prefix: String,
    /// How many load accounts exist; default: one per user.
    #[arg(long)]
    pub accounts: Option<u64>,
    /// File holding the load accounts' password.
    #[arg(long)]
    pub password_file: PathBuf,
    /// The checkout whose scenario files run.
    #[arg(long, default_value = ".")]
    pub root: PathBuf,
    /// Highest error rate that passes, 0 to 1.
    #[arg(long, default_value_t = 0.01)]
    pub max_error_rate: f64,
    /// Highest p95 in milliseconds that passes (total, without sign-in).
    #[arg(long, default_value_t = 500.0)]
    pub max_p95_ms: f64,
    /// Also write the report as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
    /// Also write the report as Markdown to this file.
    #[arg(long)]
    pub markdown: Option<PathBuf>,
}

fn seconds(value: f64, name: &str) -> Result<Duration, String> {
    Duration::try_from_secs_f64(value).map_err(|_| format!("--{name}: {value} is not a number of seconds"))
}

/// Runs the load test of `args` and writes the files it names.
///
/// # Errors
///
/// What kept the run from starting or its files from being written; a run
/// that misses its thresholds is an `Ok` report that did not pass.
pub async fn run(args: Args) -> Result<Report, String> {
    if args.users == 0 {
        return Err("--users: at least 1".to_owned());
    }
    let password = std::fs::read_to_string(&args.password_file)
        .map_err(|error| format!("--password-file {}: {error}", args.password_file.display()))?;
    let password = password.trim_end_matches(['\r', '\n']).to_owned();
    let plan = scenario::Plan::new(scenario::load(&args.root)?)?;
    let run = args.run.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs())
            .to_string()
    });
    let config = Config {
        base_url: args.base_url.trim_end_matches('/').to_owned(),
        users: args.users,
        ramp_up: seconds(args.ramp_up, "ramp-up")?,
        duration: seconds(args.duration, "duration")?,
        think: seconds(args.think, "think")?,
        timeout: seconds(args.timeout, "timeout")?,
        seed: args.seed,
        run: run.clone(),
        accounts_prefix: args.accounts_prefix,
        accounts: args.accounts.unwrap_or(args.users),
        password,
    };
    let setup = Setup {
        base_url: config.base_url.clone(),
        users: config.users,
        ramp_up_s: args.ramp_up,
        duration_s: args.duration,
        think_s: args.think,
        seed: config.seed,
        run,
        areas: plan.areas.iter().map(|(area, _)| area.clone()).collect(),
    };
    let measured = runner::run(config, plan).await?;
    let (steps, total, login) = stats::rows(&measured.stats, measured.window);
    let thresholds = Thresholds {
        max_error_rate: args.max_error_rate,
        max_p95_ms: args.max_p95_ms,
    };
    let report = Report::new(setup, thresholds, measured.signed_in, steps, total, login);
    write(&report, args.json.as_deref(), args.markdown.as_deref())?;
    Ok(report)
}

fn write(report: &Report, json: Option<&Path>, markdown: Option<&Path>) -> Result<(), String> {
    if let Some(path) = json {
        let json = serde_json::to_string_pretty(report).map_err(|error| error.to_string())?;
        std::fs::write(path, json + "\n").map_err(|error| format!("{}: {error}", path.display()))?;
    }
    if let Some(path) = markdown {
        std::fs::write(path, report.markdown()).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}
