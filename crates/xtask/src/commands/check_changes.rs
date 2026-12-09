//! `cargo xtask check-changes`: form of the changelog fragments in `changes/`
//! and the reason line of every entry in `CHANGELOG.md` (CHG-01).

use std::path::Path;

pub const USAGE: &str = "";

pub fn run(_args: &[String]) -> Result<(), Vec<String>> {
    let fragments = crate::check_dir("changes", |_, text| crate::changes::check_fragment(text));
    let changelog: Vec<String> = if Path::new("CHANGELOG.md").exists() {
        let text = crate::read_file("CHANGELOG.md")?;
        crate::changes::check_changelog(&text)
            .into_iter()
            .map(|problem| format!("CHANGELOG.md: {problem}"))
            .collect()
    } else {
        Vec::new()
    };
    match fragments {
        Ok(()) if changelog.is_empty() => Ok(()),
        Ok(()) => Err(changelog),
        Err(mut problems) => {
            problems.extend(changelog);
            Err(problems)
        }
    }
}
