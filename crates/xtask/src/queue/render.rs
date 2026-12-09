//! The queue as Markdown for the coordinator, and as terse JSON.

use super::model::{Package, PackageKind, Phase, Queue};
use serde::Serialize;

/// What the loop reads with `--json`: no entries list, no pack texts.
#[derive(Debug, Serialize)]
pub struct Terse<'a> {
    pub phase: Phase,
    pub packages: &'a [Package],
    pub pulls: &'a super::model::PullSection,
    pub builders: super::model::Builders,
    pub to_clarify: &'a [u64],
    pub questions: &'a [super::model::Question],
    pub stale: &'a super::model::Stale,
    pub inversions: &'a [super::model::Inversion],
    pub recurring: &'a [super::model::RecurringLine],
}

#[must_use]
pub fn terse(queue: &Queue) -> Terse<'_> {
    Terse {
        phase: queue.phase,
        packages: &queue.packages,
        pulls: &queue.pulls,
        builders: queue.builders,
        to_clarify: &queue.to_clarify,
        questions: &queue.questions,
        stale: &queue.stale,
        inversions: &queue.inversions,
        recurring: &queue.recurring,
    }
}

fn numbers(items: &[u64]) -> String {
    items
        .iter()
        .map(|number| format!("#{number}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn section(title: &str, rows: Vec<String>) -> Vec<String> {
    if rows.is_empty() {
        Vec::new()
    } else {
        [vec![String::new(), format!("## {title}"), String::new()], rows].concat()
    }
}

fn package_line(index: usize, work: &Package) -> String {
    let target = match (work.kind, work.pull) {
        (PackageKind::Pull, Some(number)) => format!("PR #{number}"),
        _ => format!("new PR `{}`", work.branch.as_deref().unwrap_or("")),
    };
    let stage = work
        .stage
        .map_or_else(|| "own PR".to_owned(), |stage| format!("stage {stage}"));
    let closes = if work.issues.is_empty() {
        String::new()
    } else {
        format!(", closes {}", numbers(&work.issues))
    };
    let warning = work
        .warning
        .as_ref()
        .map_or_else(String::new, |text| format!(" **{text}**"));
    format!(
        "{}. {target} ({stage}: {}{closes}); {}; pack `{}` (~{} tokens){warning}",
        index + 1,
        work.reason,
        work.note,
        work.pack,
        work.tokens
    )
}

fn header_lines(queue: &Queue) -> Vec<String> {
    let phase = match queue.phase {
        Phase::Build => "build",
        Phase::Idle => "idle",
    };
    let pulls = &queue.pulls;
    vec![
        "# Loop queue".to_owned(),
        String::new(),
        format!("Phase: **{phase}**"),
        format!(
            "Own pull requests: {} of {}{}",
            pulls.owned,
            pulls.limit,
            if pulls.room { "" } else { " (no room)" }
        ),
        format!(
            "Builders: {} of {} ({} free)",
            queue.builders.active, queue.builders.limit, queue.builders.free
        ),
        format!(
            "Recurring tasks due: {}",
            queue.recurring.iter().filter(|line| line.overdue >= 0).count()
        ),
    ]
}

fn order_rows(queue: &Queue) -> Vec<String> {
    queue
        .buildable
        .iter()
        .map(|entry| {
            let name = entry
                .number
                .map_or_else(|| entry.key.clone(), |number| format!("#{number}"));
            let bundle = entry
                .bundle
                .as_deref()
                .map_or_else(String::new, |key| format!(", bundle {key}"));
            format!(
                "- {name} {} (stage {}, wave {}{bundle}: {})",
                entry.title, entry.stage, entry.wave, entry.reason
            )
        })
        .collect()
}

fn item_rows(queue: &Queue) -> Vec<Vec<String>> {
    let pulls = queue
        .pulls
        .lines
        .iter()
        .map(|line| format!("- #{} {}: {}", line.number, line.title, line.status));
    let clarify = if queue.to_clarify.is_empty() {
        Vec::new()
    } else {
        vec![numbers(&queue.to_clarify)]
    };
    let questions = queue
        .questions
        .iter()
        .map(|item| format!("- #{} {}: {}", item.number, item.title, item.start));
    let blocked = queue
        .blocked
        .iter()
        .map(|item| format!("- #{} {}: {}", item.number, item.title, item.reasons.join("; ")));
    vec![
        section("Own pull requests", pulls.collect()),
        section("Clarify next (ready without Geklärt)", clarify),
        section("Questions for the owner", questions.collect()),
        section("Blocked", blocked.collect()),
    ]
}

fn warning_rows(queue: &Queue) -> Vec<Vec<String>> {
    let inversions = queue.inversions.iter().map(|item| {
        format!(
            "- #{} (wave {}) needs #{} (wave {})",
            item.issue, item.wave, item.dependency, item.dependency_wave
        )
    });
    let ready = queue
        .stale
        .issues
        .iter()
        .map(|(number, days)| format!("- #{number}: ready with Geklärt for {days} days, no pull request"));
    let progress = queue
        .stale
        .progress
        .iter()
        .map(|(number, days)| format!("- #{number}: in progress for {days} days, no branch or pull request"));
    vec![
        section("Wave inversions (fix the labels)", inversions.collect()),
        section("Stale", ready.chain(progress).collect()),
    ]
}

fn recurring_rows(queue: &Queue) -> Vec<String> {
    queue
        .recurring
        .iter()
        .map(|line| {
            let state = match (line.pull, line.overdue.signum()) {
                (Some(number), _) => format!("in progress, PR #{number}"),
                (None, 0) => "due today".to_owned(),
                (None, 1) => format!("due, {} days overdue", line.overdue),
                (None, _) => format!("next in {} days", -line.overdue),
            };
            format!("- {} (due {}): {state}", line.task, line.due)
        })
        .collect()
}

/// The queue as Markdown.
#[must_use]
pub fn markdown(queue: &Queue) -> String {
    let packages = queue
        .packages
        .iter()
        .enumerate()
        .map(|(index, work)| package_line(index, work))
        .collect();
    let mut parts = vec![
        header_lines(queue),
        section("Packages", packages),
        section("Order of the buildable work", order_rows(queue)),
        section("Recurring tasks (okf/ops/recurring.md)", recurring_rows(queue)),
    ];
    parts.extend(item_rows(queue));
    parts.extend(warning_rows(queue));
    format!("{}\n", parts.concat().join("\n"))
}
