//! `cargo xtask check-migrations`: migration IDs and history (MIG-01 to
//! MIG-04, `okf/ops/migrations.md`). Reads the working tree, the base and
//! the last release tag with git; the rules live in `crate::migrations`.

use std::fs;
use std::process::Command;

use crate::migrations::{self, DIR, Input, Set};

pub const USAGE: &str = "[--base <ref>] [--branch <name>]";

fn git(args: &[&str]) -> Result<String, Vec<String>> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|error| vec![format!("git: {error}")])?;
    if !output.status.success() {
        return Err(vec![format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )]);
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The migrations in `DIR` of the working tree.
fn working_tree() -> Result<Set, Vec<String>> {
    let entries = fs::read_dir(DIR).map_err(|error| vec![format!("{DIR}: {error}")])?;
    let mut set = Set::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(id) = migrations::id_of(&name) {
            set.insert(id.to_owned(), crate::read_file(&entry.path().to_string_lossy())?);
        }
    }
    Ok(set)
}

/// The migrations in `DIR` at `reference`; empty when the directory is not there.
fn at(reference: &str) -> Result<Set, Vec<String>> {
    let names = git(&["ls-tree", "--name-only", &format!("{reference}:{DIR}")]).unwrap_or_default();
    let mut set = Set::new();
    for name in names.lines() {
        if let Some(id) = migrations::id_of(name) {
            set.insert(id.to_owned(), git(&["show", &format!("{reference}:{DIR}/{name}")])?);
        }
    }
    Ok(set)
}

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask check-migrations {USAGE}")];
    let (mut base, mut branch) = (None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--base" => base = Some(rest.next().ok_or_else(usage)?.clone()),
            "--branch" => branch = Some(rest.next().ok_or_else(usage)?.clone()),
            _ => return Err(usage()),
        }
    }
    let base = match base {
        Some(base) => Some(base),
        None => git(&["merge-base", "HEAD", "origin/main"]).ok().map(|out| out.trim().to_owned()),
    };
    let branch = match branch {
        Some(branch) => branch,
        None => git(&["rev-parse", "--abbrev-ref", "HEAD"])?.trim().to_owned(),
    };
    let tags: Vec<String> = git(&["tag", "--list"])?.lines().map(str::to_owned).collect();
    let current = working_tree()?;
    let base_set = base.as_deref().map(at).transpose()?;
    let release = migrations::last_release(&tags);
    let release_set = release.map(at).transpose()?;
    let mut notes = Vec::new();
    if base.is_none() {
        notes.push("no base (origin/main not fetched): append-only against the base skipped".to_owned());
    }
    if release.is_none() {
        notes.push("no release tag yet: MIG-03 and the release history skipped".to_owned());
    }
    for note in notes {
        crate::print(&format!("notice: {note}\n"))?;
    }
    let problems = migrations::check(&Input {
        current: &current,
        base: base_set.as_ref(),
        release: release.zip(release_set.as_ref()),
        hotfix: branch.starts_with("hotfix/"),
    });
    if problems.is_empty() {
        crate::print(&format!("{} migrations, rules MIG-01 to MIG-04 hold\n", current.len()))?;
        Ok(())
    } else {
        Err(problems)
    }
}
