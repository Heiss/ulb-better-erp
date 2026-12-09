//! `cargo xtask release-notes <version> [changelog]`: prints the changelog
//! section of a version, the body of its GitHub release.

use crate::{read_file, release};

pub const USAGE: &str = "<version> [CHANGELOG.md]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let version = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask release-notes {USAGE}")])?;
    let path = args.get(1).map_or("CHANGELOG.md", String::as_str);
    let changelog = read_file(path)?;
    let notes = release::notes(&changelog, version).ok_or_else(|| vec![format!("{path}: no section for {version}")])?;
    crate::print(&format!("{notes}\n"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_of_a_known_version_and_errors() {
        let path = std::env::temp_dir().join(format!("xtask-notes-{}.md", std::process::id()));
        std::fs::write(&path, "# Änderungen\n\n## 26.12.1 (2026-12-08)\n\n- a\n").unwrap();
        let path = path.to_string_lossy().into_owned();
        assert_eq!(run(&["26.12.1".to_owned(), path.clone()]), Ok(()));
        assert_eq!(
            run(&["26.12.9".to_owned(), path.clone()]),
            Err(vec![format!("{path}: no section for 26.12.9")])
        );
        assert_eq!(run(&[]), Err(vec![format!("usage: cargo xtask release-notes {USAGE}")]));
    }
}
