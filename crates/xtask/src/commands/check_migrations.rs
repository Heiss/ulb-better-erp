//! `cargo xtask check-migrations`: migration IDs and history (MIG-01 to
//! MIG-04, `okf/ops/migrations.md`). Reads the working tree, the base and
//! the last release tag with git; the rules live in `crate::migrations`.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::migrations::{self, DIR, Input, Set};

pub const USAGE: &str = "[--base <ref>] [--branch <name>] [--root <dir>]";

fn git(root: &Path, args: &[&str]) -> Result<String, Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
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
fn working_tree(root: &Path) -> Result<Set, Vec<String>> {
    let entries = fs::read_dir(root.join(DIR)).map_err(|error| vec![format!("{DIR}: {error}")])?;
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
fn at(root: &Path, reference: &str) -> Result<Set, Vec<String>> {
    let names = git(root, &["ls-tree", "--name-only", &format!("{reference}:{DIR}")]).unwrap_or_default();
    let mut set = Set::new();
    for name in names.lines() {
        if let Some(id) = migrations::id_of(name) {
            set.insert(id.to_owned(), git(root, &["show", &format!("{reference}:{DIR}/{name}")])?);
        }
    }
    Ok(set)
}

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask check-migrations {USAGE}")];
    let (mut base, mut branch, mut root) = (None, None, ".".to_owned());
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--base" => base = Some(rest.next().ok_or_else(usage)?.clone()),
            "--branch" => branch = Some(rest.next().ok_or_else(usage)?.clone()),
            "--root" => root.clone_from(rest.next().ok_or_else(usage)?),
            _ => return Err(usage()),
        }
    }
    let root = Path::new(&root);
    let base = match base {
        Some(base) => Some(base),
        None => git(root, &["merge-base", "HEAD", "origin/main"]).ok().map(|out| out.trim().to_owned()),
    };
    let branch = match branch {
        Some(branch) => branch,
        None => git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?.trim().to_owned(),
    };
    let tags: Vec<String> = git(root, &["tag", "--list"])?.lines().map(str::to_owned).collect();
    let current = working_tree(root)?;
    let base_set = base.as_deref().map(|base| at(root, base)).transpose()?;
    let release = migrations::last_release(&tags);
    let release_set = release.map(|tag| at(root, tag)).transpose()?;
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

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "2026_12_08_183000_create_org_tables";
    const B: &str = "2026_12_09_080000_add_reasons";

    fn sh(root: &Path, args: &[&str]) {
        let status = Command::new("git").arg("-C").arg(root).args(args).output().unwrap();
        assert!(status.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&status.stderr));
    }

    /// A repository with migration A committed on `main` and tagged 26.12.1.
    fn repo(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-migrations-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(DIR)).unwrap();
        sh(&root, &["init", "-q", "-b", "main"]);
        sh(&root, &["config", "user.email", "ci@example.invalid"]);
        sh(&root, &["config", "user.name", "ci"]);
        sh(&root, &["config", "commit.gpgsign", "false"]);
        fs::write(root.join(DIR).join(format!("{A}.rs")), "// a\n").unwrap();
        sh(&root, &["add", "-A"]);
        sh(&root, &["commit", "-q", "-m", "a"]);
        sh(&root, &["tag", "26.12.1"]);
        root
    }

    fn args(root: &Path, extra: &[&str]) -> Vec<String> {
        let mut out = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
        out.extend(extra.iter().map(|arg| (*arg).to_owned()));
        out
    }

    #[test]
    fn a_new_migration_after_the_release_passes() {
        let root = repo("new");
        fs::write(root.join(DIR).join(format!("{B}.rs")), "// b\n").unwrap();
        fs::write(root.join(DIR).join("README.md"), "not a migration").unwrap();
        assert_eq!(run(&args(&root, &["--base", "HEAD", "--branch", "main"])), Ok(()));
        // Without --base and --branch: no origin/main, the branch from git.
        assert_eq!(run(&args(&root, &[])), Ok(()));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_changed_released_migration_fails() {
        let root = repo("changed");
        fs::write(root.join(DIR).join(format!("{A}.rs")), "// changed\n").unwrap();
        let problems = run(&args(&root, &["--base", "HEAD", "--branch", "main"])).unwrap_err();
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().all(|problem| problem.starts_with(A)), "{problems:?}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_hotfix_with_a_new_migration_fails() {
        let root = repo("hotfix");
        fs::write(root.join(DIR).join(format!("{B}.rs")), "// b\n").unwrap();
        assert_eq!(
            run(&args(&root, &["--base", "HEAD", "--branch", "hotfix/26.12.1"])),
            Err(vec![format!("{B}: a hotfix brings no new migration (MIG-04)")])
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn bad_arguments_and_missing_directory_fail() {
        let usage = vec![format!("usage: cargo xtask check-migrations {USAGE}")];
        for bad in [&["--what"][..], &["--base"], &["--branch"], &["--root"]] {
            let bad: Vec<String> = bad.iter().map(|arg| (*arg).to_owned()).collect();
            assert_eq!(run(&bad), Err(usage.clone()));
        }
        let empty = std::env::temp_dir().join(format!("xtask-migrations-none-{}", std::process::id()));
        fs::create_dir_all(&empty).unwrap();
        assert!(run(&args(&empty, &["--branch", "main"])).is_err());
        fs::remove_dir_all(&empty).unwrap();
    }
}
