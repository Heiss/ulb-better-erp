//! What every request measured, per step, and the summary rows of the
//! report. Pure functions: the numbers of a run come only from its samples.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Serialize;

/// The step the report names for signing in; it is shown on its own row
/// and does not count into the total.
pub const LOGIN: &str = "auth.login";

/// How one request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// An HTTP answer; `ok` when its status was expected.
    Status { status: u16, ok: bool },
    /// No answer in time.
    Timeout,
    /// No connection, or the connection broke.
    Transport,
    /// A `{variable}` of the step had no value: an earlier capture failed.
    Unfilled,
}

impl Outcome {
    #[must_use]
    pub fn is_ok(self) -> bool {
        matches!(self, Self::Status { ok: true, .. })
    }

    /// The key the report counts it under.
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::Status { status, .. } => status.to_string(),
            Self::Timeout => "timeout".to_owned(),
            Self::Transport => "transport".to_owned(),
            Self::Unfilled => "missing-variable".to_owned(),
        }
    }
}

/// The samples of one step.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StepStats {
    /// Latency of every request, in microseconds.
    pub latencies_us: Vec<u64>,
    pub errors: u64,
    /// Count per outcome key (`200`, `422`, `timeout`, …).
    pub outcomes: BTreeMap<String, u64>,
}

/// The samples of a run (or of one virtual user, merged at the end).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Stats {
    pub steps: BTreeMap<String, StepStats>,
}

impl Stats {
    pub fn record(&mut self, step: &str, outcome: Outcome, latency: Duration) {
        let stats = self.steps.entry(step.to_owned()).or_default();
        stats
            .latencies_us
            .push(u64::try_from(latency.as_micros()).unwrap_or(u64::MAX));
        if !outcome.is_ok() {
            stats.errors += 1;
        }
        *stats.outcomes.entry(outcome.key()).or_default() += 1;
    }

    pub fn merge(&mut self, other: Self) {
        for (name, theirs) in other.steps {
            let ours = self.steps.entry(name).or_default();
            ours.latencies_us.extend(theirs.latencies_us);
            ours.errors += theirs.errors;
            for (key, count) in theirs.outcomes {
                *ours.outcomes.entry(key).or_default() += count;
            }
        }
    }
}

/// One row of the report.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub step: String,
    pub requests: u64,
    pub errors: u64,
    /// errors / requests; 0 without requests.
    pub error_rate: f64,
    /// Requests per second over the measured window.
    pub throughput: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub outcomes: BTreeMap<String, u64>,
}

/// The nearest-rank percentile `p` (0 < p ≤ 100) of ascending `sorted`.
#[must_use]
pub fn percentile(sorted: &[u64], p: u32) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let n = sorted.len();
    let rank = (u64::from(p) * n as u64).div_ceil(100).max(1);
    let index = usize::try_from(rank).unwrap_or(n).min(n) - 1;
    Some(sorted[index])
}

#[allow(clippy::cast_precision_loss)]
fn ms(us: Option<u64>) -> f64 {
    us.map_or(0.0, |us| us as f64 / 1000.0)
}

/// The row of `name` over `parts`, measured over `window`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn row<'a>(name: &str, parts: impl IntoIterator<Item = &'a StepStats>, window: Duration) -> Row {
    let mut latencies = Vec::new();
    let mut errors = 0;
    let mut outcomes = BTreeMap::new();
    for part in parts {
        latencies.extend_from_slice(&part.latencies_us);
        errors += part.errors;
        for (key, count) in &part.outcomes {
            *outcomes.entry(key.clone()).or_default() += count;
        }
    }
    latencies.sort_unstable();
    let requests = latencies.len() as u64;
    let seconds = window.as_secs_f64();
    Row {
        step: name.to_owned(),
        requests,
        errors,
        error_rate: if requests == 0 {
            0.0
        } else {
            errors as f64 / requests as f64
        },
        throughput: if seconds > 0.0 { requests as f64 / seconds } else { 0.0 },
        p50_ms: ms(percentile(&latencies, 50)),
        p95_ms: ms(percentile(&latencies, 95)),
        p99_ms: ms(percentile(&latencies, 99)),
        max_ms: ms(latencies.last().copied()),
        outcomes,
    }
}

/// A row per step (sorted by name), the total of all steps except signing
/// in, and the sign-in row.
#[must_use]
pub fn rows(stats: &Stats, window: Duration) -> (Vec<Row>, Row, Row) {
    let per_step = stats
        .steps
        .iter()
        .filter(|(name, _)| name.as_str() != LOGIN)
        .map(|(name, part)| row(name, [part], window))
        .collect();
    let total = row(
        "total",
        stats
            .steps
            .iter()
            .filter(|(name, _)| name.as_str() != LOGIN)
            .map(|(_, part)| part),
        window,
    );
    let login = row(LOGIN, stats.steps.get(LOGIN), window);
    (per_step, total, login)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: Outcome = Outcome::Status { status: 200, ok: true };

    #[test]
    fn nearest_rank_percentiles() {
        let hundred: Vec<u64> = (1..=100).collect();
        assert_eq!(percentile(&hundred, 50), Some(50));
        assert_eq!(percentile(&hundred, 95), Some(95));
        assert_eq!(percentile(&hundred, 99), Some(99));
        assert_eq!(percentile(&hundred, 100), Some(100));
        assert_eq!(percentile(&[7], 95), Some(7));
        assert_eq!(percentile(&[1, 2, 3], 50), Some(2));
        assert_eq!(percentile(&[1, 2, 3, 4], 50), Some(2));
        assert_eq!(percentile(&[1, 2, 3, 4], 51), Some(3));
        assert_eq!(percentile(&[], 95), None);
    }

    #[test]
    fn outcomes_count_errors_by_kind() {
        assert!(OK.is_ok());
        let wrong = Outcome::Status { status: 422, ok: false };
        assert!(!wrong.is_ok() && !Outcome::Timeout.is_ok() && !Outcome::Transport.is_ok());
        assert!(!Outcome::Unfilled.is_ok());
        assert_eq!(
            [OK, wrong, Outcome::Timeout, Outcome::Transport, Outcome::Unfilled].map(Outcome::key),
            ["200", "422", "timeout", "transport", "missing-variable"]
        );
    }

    fn sample() -> Stats {
        let mut a = Stats::default();
        a.record("home", OK, Duration::from_millis(10));
        a.record("home", Outcome::Timeout, Duration::from_millis(30));
        a.record(LOGIN, OK, Duration::from_millis(300));
        let mut b = Stats::default();
        b.record("home", OK, Duration::from_millis(20));
        b.record(
            "write",
            Outcome::Status { status: 419, ok: false },
            Duration::from_millis(40),
        );
        a.merge(b);
        a
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn records_merge_into_one_row_per_step() {
        let (steps, _, _) = rows(&sample(), Duration::from_secs(2));
        assert_eq!(
            steps.iter().map(|row| row.step.as_str()).collect::<Vec<_>>(),
            ["home", "write"]
        );
        let home = &steps[0];
        assert_eq!((home.requests, home.errors), (3, 1));
        assert!(close(home.error_rate, 1.0 / 3.0) && close(home.throughput, 1.5));
        assert!(close(home.p50_ms, 20.0) && close(home.max_ms, 30.0));
        assert_eq!(home.outcomes.get("timeout"), Some(&1));
    }

    #[test]
    fn the_total_leaves_out_signing_in() {
        let (_, total, login) = rows(&sample(), Duration::from_secs(2));
        assert_eq!((total.requests, total.errors), (4, 2));
        assert!(close(total.p95_ms, 40.0));
        assert_eq!((login.requests, login.errors), (1, 0));
        assert!(close(login.p95_ms, 300.0));
    }

    #[test]
    fn an_empty_run_gives_zero_rows() {
        let (steps, total, login) = rows(&Stats::default(), Duration::ZERO);
        assert_eq!(steps.len(), 0);
        for row in [total, login] {
            assert_eq!((row.requests, row.errors), (0, 0));
            assert!(row.error_rate == 0.0 && row.throughput == 0.0 && row.p95_ms == 0.0);
        }
    }
}
