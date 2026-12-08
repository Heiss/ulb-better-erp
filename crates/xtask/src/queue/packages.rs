//! Cuts the ordered entries into at most `PACKAGE_LIMIT` packages; one
//! package is one pull request.

use super::model::{
    BUNDLE_LIMIT, CiGate, Entry, EntryKind, MergeState, OWN_PULL_LIMIT, PACK_FOLDER, PACKAGE_LIMIT, Package,
    PackageKind, Pull,
};
use super::order::{is_own, named_by};
use std::collections::BTreeSet;

/// The status of a pull request, in the order the checks are made.
#[must_use]
pub fn pull_status(pull: &Pull) -> &'static str {
    match (pull.draft, pull.state, pull.ci_gate) {
        (true, _, _) => "draft",
        (false, MergeState::Dirty, _) => "conflict",
        (false, _, CiGate::Failure) => "ci red",
        (false, _, CiGate::Pending) => "ci pending",
        (false, MergeState::Behind, _) => "behind main",
        (false, MergeState::Unknown, _) => "state unknown",
        (false, _, CiGate::None) => "no ci",
        (false, _, CiGate::Success) => "ready to merge",
    }
}

/// What an own pull request needs by its status; waiting for CI or merge needs no work.
#[must_use]
pub fn pull_action(status: &str) -> Option<&'static str> {
    match status {
        "draft" => Some("finish it and mark it ready for review"),
        "conflict" => Some("resolve the conflict with main"),
        "ci red" => Some("repair the red CI"),
        "behind main" => Some("bring it up to date with main"),
        "no ci" => Some("start its CI"),
        _ => None,
    }
}

/// The words of a title as a branch name: lower-case ASCII letters and digits, at most four words.
#[must_use]
pub fn slug_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let cleaned: String = lower
        .chars()
        .map(|letter| if letter.is_ascii_alphanumeric() { letter } else { ' ' })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().take(4).collect();
    let mut slug: String = words.join("-").chars().take(40).collect();
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

fn pack_path(name: &str) -> String {
    format!("{PACK_FOLDER}/{name}.md")
}

fn pull_package(pull: &Pull, note: &str) -> Package {
    let name = format!("pr-{}", pull.number);
    Package {
        pack: pack_path(&name),
        name,
        kind: PackageKind::Pull,
        pull: Some(pull.number),
        branch: Some(pull.branch.clone()),
        issues: named_by(pull).into_iter().collect(),
        stage: None,
        bundle: None,
        reason: format!("open pull request: {}", pull_status(pull)),
        note: note.to_owned(),
        tokens: 0,
        warning: None,
    }
}

/// The own pull requests that need work, the oldest first.
fn own_packages(pulls: &[Pull]) -> Vec<Package> {
    let mut own: Vec<&Pull> = pulls.iter().filter(|pull| is_own(pull)).collect();
    own.sort_by(|left, right| (&left.created_at, left.number).cmp(&(&right.created_at, right.number)));
    own.into_iter()
        .filter_map(|pull| pull_action(pull_status(pull)).map(|note| pull_package(pull, note)))
        .collect()
}

/// Whether `entry` may join a package that starts with `first`: same stage and
/// wave; the same bundle, or without bundles a shared domain.
fn fits(first: &Entry, entry: &Entry) -> bool {
    let together = match (&first.bundle, &entry.bundle) {
        (Some(left), Some(right)) => left == right,
        (None, None) => entry.domains.iter().any(|domain| first.domains.contains(domain)),
        _ => false,
    };
    entry.kind == EntryKind::Issue
        && !entry.closing
        && entry.stage == first.stage
        && entry.wave == first.wave
        && together
}

/// The partners of the first entry, children of the same parent first.
fn partners_of<'a>(first: &Entry, rest: &[&'a Entry]) -> Vec<&'a Entry> {
    if first.kind != EntryKind::Issue || first.closing {
        return Vec::new();
    }
    let mut found: Vec<&Entry> = rest.iter().copied().filter(|entry| fits(first, entry)).collect();
    found.sort_by_key(|entry| u8::from(first.parent.is_none() || entry.parent != first.parent));
    found.truncate(BUNDLE_LIMIT - 1);
    found
}

fn why_of(first: &Entry, partners: &[&Entry]) -> String {
    match (first.kind, first.closing, partners.is_empty(), &first.bundle) {
        (EntryKind::Nightly, ..) => format!("no issue: {}", first.reason),
        (_, true, ..) => "closing package of its parent: acceptance, cleanup, OKF".to_owned(),
        (_, _, true, Some(bundle)) => {
            format!("one issue: no other buildable issue of bundle `{bundle}` in this stage and wave")
        }
        (_, _, true, None) => "one issue: no other buildable issue of its domain in this stage and wave".to_owned(),
        (_, _, false, Some(bundle)) => format!("bundled by bundle `{bundle}`"),
        (_, _, false, None) => "bundled by a shared domain label".to_owned(),
    }
}

fn new_package(first: &Entry, partners: &[&Entry]) -> Package {
    let issues: Vec<u64> = std::iter::once(first)
        .chain(partners.iter().copied())
        .filter_map(|entry| entry.number)
        .collect();
    let numbers: Vec<String> = issues.iter().map(u64::to_string).collect();
    let (name, branch) = match first.kind {
        EntryKind::Issue => (
            format!("issue-{}", numbers.join("-")),
            format!("claude/{}-{}", slug_of(&first.title), first.key),
        ),
        EntryKind::Nightly => (
            format!("nightly-{}", slug_of(&first.key)),
            format!("claude/nightly-{}", slug_of(&first.key)),
        ),
    };
    Package {
        pack: pack_path(&name),
        name,
        kind: PackageKind::New,
        pull: None,
        branch: Some(branch),
        issues,
        stage: Some(first.stage),
        bundle: first.bundle.clone(),
        reason: first.reason.clone(),
        note: why_of(first, partners),
        tokens: 0,
        warning: None,
    }
}

/// The state of the cutting: room under the own pull request limit (stage 1
/// may go one below zero, reference #710), the used entries by index, the bundles taken.
#[derive(Debug)]
struct Cutting {
    room: i64,
    used: BTreeSet<usize>,
    bundles: BTreeSet<String>,
}

fn package_at(index: usize, entries: &[Entry], cutting: &mut Cutting) -> Option<Package> {
    let entry = &entries[index];
    let floor = i64::from(entry.stage != 1);
    let bundle_taken = entry
        .bundle
        .as_ref()
        .is_some_and(|bundle| cutting.bundles.contains(bundle));
    if cutting.room < floor || bundle_taken || cutting.used.contains(&index) {
        return None;
    }
    let rest: Vec<(usize, &Entry)> = entries
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index && !cutting.used.contains(other))
        .collect();
    let rest_entries: Vec<&Entry> = rest.iter().map(|(_, entry)| *entry).collect();
    let partners = partners_of(entry, &rest_entries);
    for (other, candidate) in &rest {
        if partners.iter().any(|partner| std::ptr::eq(*partner, *candidate)) {
            cutting.used.insert(*other);
        }
    }
    cutting.used.insert(index);
    cutting.bundles.extend(entry.bundle.clone());
    cutting.room -= 1;
    Some(new_package(entry, &partners))
}

/// At most `PACKAGE_LIMIT` packages: stage 1 first, then the own pull requests
/// that need work, then the other entries in their order. One new package per
/// bundle, so that two packages never change the same bundle crate.
#[must_use]
pub fn packages_of(entries: &[Entry], pulls: &[Pull]) -> Vec<Package> {
    let owned = pulls.iter().filter(|pull| is_own(pull)).count();
    let room = i64::try_from(OWN_PULL_LIMIT).unwrap_or(0) - i64::try_from(owned).unwrap_or(i64::MAX);
    let mut cutting = Cutting {
        room,
        used: BTreeSet::new(),
        bundles: BTreeSet::new(),
    };
    let mut packages = Vec::new();
    let mut take = |stage_one: bool, packages: &mut Vec<Package>| {
        for index in 0..entries.len() {
            if packages.len() < PACKAGE_LIMIT && (entries[index].stage == 1) == stage_one {
                packages.extend(package_at(index, entries, &mut cutting));
            }
        }
    };
    take(true, &mut packages);
    let free = PACKAGE_LIMIT.saturating_sub(packages.len());
    packages.extend(own_packages(pulls).into_iter().take(free));
    take(false, &mut packages);
    packages
}
