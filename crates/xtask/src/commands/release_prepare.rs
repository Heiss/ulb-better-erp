//! `cargo xtask release-prepare`: the metadata commit of a release pull
//! request (`okf/ops/release.md`). Writes `VERSION`, puts the new section on
//! top of `CHANGELOG.md` and removes the fragments it consumed; prints the
//! version. With `--dry-run` it only prints the section (CI on pull requests).

use std::fs;
use std::path::Path;

use crate::{read_file, release};

pub const USAGE: &str = "--date <YYYY-MM-DD> --tags <file> [--root <dir>] [--dry-run]";

struct Options {
    date: String,
    tags: String,
    root: String,
    dry_run: bool,
}

fn options(args: &[String]) -> Result<Options, Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask release-prepare {USAGE}")];
    let (mut date, mut tags, mut root, mut dry_run) = (None, None, ".".to_owned(), false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--date" => date = rest.next().cloned(),
            "--tags" => tags = rest.next().cloned(),
            "--root" => root = rest.next().cloned().ok_or_else(usage)?,
            "--dry-run" => dry_run = true,
            _ => return Err(usage()),
        }
    }
    Ok(Options {
        date: date.ok_or_else(usage)?,
        tags: tags.ok_or_else(usage)?,
        root,
        dry_run,
    })
}

/// Year and month of a `YYYY-MM-DD` date.
fn year_month(date: &str) -> Result<(u32, u32), Vec<String>> {
    let bad = || vec![format!("--date `{date}` is not YYYY-MM-DD")];
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts.as_slice() else { return Err(bad()) };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return Err(bad());
    }
    let year: u32 = year.parse().map_err(|_| bad())?;
    let month: u32 = month.parse().map_err(|_| bad())?;
    let day: u32 = day.parse().map_err(|_| bad())?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(bad());
    }
    Ok((year, month))
}

/// The fragments of `changes/`: every `.md` file except `README.md`.
fn fragments(dir: &Path) -> Result<Vec<release::Fragment>, Vec<String>> {
    let entries = fs::read_dir(dir).map_err(|error| vec![format!("{}: {error}", dir.display())])?;
    let mut out = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if Path::new(&name).extension().is_some_and(|ext| ext == "md") && name != "README.md" {
            out.push((name, read_file(&entry.path().to_string_lossy())?));
        }
    }
    Ok(out)
}

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let options = options(args)?;
    let (year, month) = year_month(&options.date)?;
    let tags: Vec<String> = read_file(&options.tags)?.lines().map(str::trim).map(str::to_owned).collect();
    let version = release::next_version(year, month, &tags);
    let root = Path::new(&options.root);
    let changes = root.join("changes");
    let fragments = fragments(&changes)?;
    if options.dry_run && fragments.is_empty() {
        crate::print("no changelog fragments: a release now would be refused\n")?;
        return Ok(());
    }
    let section = release::section(&version, &options.date, &fragments)?;
    if options.dry_run {
        crate::print(&format!("{section}\n"))?;
        return Ok(());
    }
    let io = |error: std::io::Error| vec![error.to_string()];
    let changelog_path = root.join("CHANGELOG.md");
    let changelog = fs::read_to_string(&changelog_path).unwrap_or_default();
    fs::write(&changelog_path, release::prepend(&changelog, &section)).map_err(io)?;
    fs::write(root.join("VERSION"), format!("{version}\n")).map_err(io)?;
    for (name, _) in &fragments {
        fs::remove_file(changes.join(name)).map_err(io)?;
    }
    crate::print(&format!("{version}\n"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-release-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("changes")).unwrap();
        fs::write(dir.join("changes/README.md"), "# Changelog fragments\n").unwrap();
        fs::write(dir.join("changes/a.md"), "---\nart: neu\nwarum: Weil es gebraucht wurde.\n---\n\nEtwas Neues.\n").unwrap();
        fs::write(dir.join("tags.txt"), "26.12.1\n").unwrap();
        dir
    }

    fn args(dir: &Path, extra: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = ["--date", "2026-12-08", "--tags"].map(str::to_owned).to_vec();
        out.push(dir.join("tags.txt").to_string_lossy().into_owned());
        out.push("--root".to_owned());
        out.push(dir.to_string_lossy().into_owned());
        out.extend(extra.iter().map(|arg| (*arg).to_owned()));
        out
    }

    #[test]
    fn prepare_writes_version_and_changelog_and_consumes_fragments() {
        let dir = fresh("write");
        assert_eq!(run(&args(&dir, &[])), Ok(()));
        assert_eq!(fs::read_to_string(dir.join("VERSION")).unwrap(), "26.12.2\n");
        let changelog = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap();
        assert_eq!(changelog, "# Änderungen\n\n## 26.12.2 (2026-12-08)\n\n### Neu\n\n- Etwas Neues.\n  Warum: Weil es gebraucht wurde.\n");
        assert_eq!(crate::changes::check_changelog(&changelog), Vec::<String>::new());
        assert!(!dir.join("changes/a.md").exists());
        assert!(dir.join("changes/README.md").exists());
        // Nothing left to release.
        assert!(run(&args(&dir, &[])).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dry_run_changes_nothing() {
        let dir = fresh("dry");
        assert_eq!(run(&args(&dir, &["--dry-run"])), Ok(()));
        assert!(!dir.join("VERSION").exists());
        assert!(dir.join("changes/a.md").exists());
        fs::remove_file(dir.join("changes/a.md")).unwrap();
        // Without fragments a dry run passes (CI on main), a real one fails.
        assert_eq!(run(&args(&dir, &["--dry-run"])), Ok(()));
        assert!(run(&args(&dir, &[])).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bad_arguments_fail() {
        let usage = vec![format!("usage: cargo xtask release-prepare {USAGE}")];
        assert_eq!(run(&[]).err(), Some(usage.clone()));
        assert_eq!(run(&["--what".to_owned()]).err(), Some(usage.clone()));
        assert_eq!(run(&["--date".to_owned(), "2026-12-08".to_owned()]).err(), Some(usage.clone()));
        assert_eq!(run(&["--root".to_owned()]).err(), Some(usage));
        let dir = fresh("bad");
        for date in ["2026-13-01", "2026-12-32", "26-12-08", "2026-1-08", "2026-12", "2026-12-0x"] {
            let mut bad = args(&dir, &[]);
            bad[1] = date.to_owned();
            assert_eq!(run(&bad).err(), Some(vec![format!("--date `{date}` is not YYYY-MM-DD")]), "{date}");
        }
        let mut missing = args(&dir, &[]);
        missing[3] = "/nonexistent/tags.txt".to_owned();
        assert!(run(&missing).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
