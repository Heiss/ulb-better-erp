//! `cargo xtask rulesets [dir]`: the ruleset import files are valid, `main`
//! has no bypass. With `RELEASE_APP_ID` set (CI reads the repository
//! variable) every app bypass is that app; without it a placeholder warns.

use std::fs;
use std::path::Path;

use crate::{read_file, rulesets};

pub const USAGE: &str = "[.github/rulesets]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    run_with(args, std::env::var("RELEASE_APP_ID").ok().as_deref())
}

/// `app` is the value of `RELEASE_APP_ID`; empty counts as unset.
fn run_with(args: &[String], app: Option<&str>) -> Result<(), Vec<String>> {
    let app = match app.map(str::trim).filter(|value| !value.is_empty()) {
        None => None,
        Some(value) => Some(
            value
                .parse::<u64>()
                .map_err(|_| vec![format!("RELEASE_APP_ID {value:?} is not a number")])?,
        ),
    };
    let dir = Path::new(args.first().map_or(".github/rulesets", String::as_str));
    let entries = fs::read_dir(dir).map_err(|error| vec![format!("{}: {error}", dir.display())])?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| Path::new(name).extension().is_some_and(|ext| ext == "json"))
        .collect();
    names.sort();
    let mut problems = Vec::new();
    for name in &names {
        let text = read_file(&dir.join(name).to_string_lossy())?;
        match serde_json::from_str(&text) {
            Ok(ruleset) => {
                let (found, placeholder) = rulesets::check(name, &ruleset, app);
                problems.extend(found);
                if placeholder {
                    crate::print(&format!(
                        "::warning file={}::{name} holds {}; the owner sets the release app ID when importing it\n",
                        dir.join(name).display(),
                        rulesets::APP_PLACEHOLDER
                    ))?;
                }
            }
            Err(error) => problems.push(format!("{name}: {error}")),
        }
    }
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_the_repository_pass() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.github/rulesets").to_owned();
        assert_eq!(run_with(&[dir], None), Ok(()));
    }

    #[test]
    fn the_app_id_must_be_a_number() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.github/rulesets").to_owned();
        assert_eq!(run_with(std::slice::from_ref(&dir), Some(" ")), Ok(()));
        assert_eq!(
            run_with(&[dir], Some("abc")),
            Err(vec!["RELEASE_APP_ID \"abc\" is not a number".to_owned()])
        );
    }

    #[test]
    fn broken_files_and_missing_dirs_fail() {
        let dir = std::env::temp_dir().join(format!("xtask-rulesets-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.json"), "{").unwrap();
        fs::write(dir.join("notes.txt"), "ignored").unwrap();
        let problems = run_with(&[dir.to_string_lossy().into_owned()], None).unwrap_err();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("a.json: "), "{problems:?}");
        fs::remove_dir_all(&dir).unwrap();
        assert!(run_with(&["/nonexistent/rulesets".to_owned()], None).is_err());
    }
}
