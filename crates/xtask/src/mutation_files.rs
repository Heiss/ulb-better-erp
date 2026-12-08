//! `cargo xtask mutation-files`: every tracked Rust file is either listed by
//! `cargo mutants --list-files` or excluded on purpose.
//!
//! Found 2026-12-08: modules declared in a file that `build.rs` generates and
//! `include!`s are invisible to cargo-mutants, so their code was silently never
//! mutated (okf/architecture/patterns/registration-by-directory.md). A file is
//! exempt when it is a test (`tests/`, a file named `tests.rs` or
//! `<module>_tests.rs`) or a build script, or matches `exclude_globs` in `.cargo/mutants.toml`.

use std::collections::BTreeSet;

/// The strings of `exclude_globs = [...]` in `.cargo/mutants.toml`, one or
/// several lines.
///
/// # Errors
/// No `exclude_globs` array, or an unclosed one.
pub fn exclude_globs(toml: &str) -> Result<Vec<String>, String> {
    let start = toml
        .lines()
        .position(|line| line.trim_start().starts_with("exclude_globs"))
        .ok_or("no `exclude_globs` in .cargo/mutants.toml")?;
    let mut array = String::new();
    for line in toml.lines().skip(start) {
        let code = line.split('#').next().unwrap_or_default();
        array.push_str(code);
        if code.contains(']') {
            return Ok(array.split('"').skip(1).step_by(2).map(str::to_owned).collect());
        }
    }
    Err("`exclude_globs` is not closed with `]`".to_owned())
}

/// Whether `path` matches `glob`: `**/` any directories, `*` any characters
/// but `/`, a glob without `/` the file name anywhere (as cargo-mutants).
#[must_use]
pub fn matches(glob: &str, path: &str) -> bool {
    if glob.contains('/') {
        return relative(glob, path);
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    segment(glob.as_bytes(), name.as_bytes())
}

/// A glob with `/` against the whole relative path, segment by segment.
fn relative(glob: &str, path: &str) -> bool {
    if let Some(rest) = glob.strip_prefix("**/") {
        return relative(rest, path) || path.split_once('/').is_some_and(|(_, tail)| relative(glob, tail));
    }
    match (glob.split_once('/'), path.split_once('/')) {
        (Some((g, g_rest)), Some((p, p_rest))) => segment(g.as_bytes(), p.as_bytes()) && relative(g_rest, p_rest),
        (None, None) => segment(glob.as_bytes(), path.as_bytes()),
        _ => false,
    }
}

/// `*` within one path segment.
fn segment(glob: &[u8], name: &[u8]) -> bool {
    match (glob.first(), name.first()) {
        (None, None) => true,
        (Some(b'*'), _) => segment(&glob[1..], name) || (!name.is_empty() && segment(glob, &name[1..])),
        (Some(g), Some(n)) => g == n && segment(&glob[1..], &name[1..]),
        _ => false,
    }
}

/// `src/../database/x.rs` as `database/x.rs`.
#[must_use]
pub fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.trim().split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

fn exempt(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "build.rs"
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.starts_with("tests/")
        || path.contains("/tests/")
}

/// One line per tracked `.rs` file that cargo-mutants does not list and
/// that is neither exempt nor excluded.
#[must_use]
pub fn unmutated(listed: &str, tracked: &str, globs: &[String]) -> Vec<String> {
    let listed: BTreeSet<String> = listed.lines().filter(|l| !l.trim().is_empty()).map(normalize).collect();
    tracked
        .lines()
        .map(normalize)
        .filter(|path| {
            std::path::Path::new(path).extension().is_some_and(|ext| ext == "rs")
                && !listed.contains(path)
                && !exempt(path)
        })
        .filter(|path| !globs.iter().any(|glob| matches(glob, path)))
        .map(|path| {
            format!(
                "{path}: cargo-mutants does not see this file; declare its module with a `mod` line \
                 (not an include!-ed list) or add an exclude glob with its reason to .cargo/mutants.toml"
            )
        })
        .collect()
}

/// [`unmutated`] with the globs of the `.cargo/mutants.toml` text `config`.
///
/// # Errors
/// The unmutated files, or a broken `exclude_globs`.
pub fn check(listed: &str, tracked: &str, config: &str) -> Result<(), Vec<String>> {
    let globs = exclude_globs(config).map_err(|error| vec![error])?;
    let problems = unmutated(listed, tracked, &globs);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_are_read_from_one_or_several_lines() {
        let one = "# c\nexclude_globs = [\"a.rs\", \"b/*.rs\"] # x\nexclude_re = [\"q\"]\n";
        assert_eq!(exclude_globs(one), Ok(vec!["a.rs".to_owned(), "b/*.rs".to_owned()]));
        let many = "exclude_globs = [\n    \"a.rs\", # why\n    \"**/shell.rs\",\n]\n";
        assert_eq!(
            exclude_globs(many),
            Ok(vec!["a.rs".to_owned(), "**/shell.rs".to_owned()])
        );
        assert!(exclude_globs("x = 1\n").is_err());
        assert!(exclude_globs("exclude_globs = [\n\"a\"\n").is_err());
    }

    #[test]
    fn globs_match_like_cargo_mutants() {
        assert!(matches("build.rs", "build.rs"));
        assert!(matches("build.rs", "crates/x/build.rs"));
        assert!(matches("src/main.rs", "src/main.rs"));
        assert!(!matches("src/main.rs", "crates/x/src/main.rs"));
        assert!(matches(
            "crates/xtask/src/commands/*.rs",
            "crates/xtask/src/commands/queue.rs"
        ));
        assert!(!matches(
            "crates/xtask/src/commands/*.rs",
            "crates/xtask/src/commands/a/mod.rs"
        ));
    }

    #[test]
    fn double_star_and_star_globs() {
        assert!(matches("**/shell.rs", "shell.rs"));
        assert!(matches("**/shell.rs", "crates/xtask/src/queue/shell.rs"));
        assert!(!matches("**/shell.rs", "crates/xtask/src/queue/shells.rs"));
        assert!(matches("database/migrations/*.rs", "database/migrations/0001_x.rs"));
        assert!(!matches("a/*.rs", "a"));
        assert!(!matches("*.rs", "x.txt"));
    }

    #[test]
    fn paths_are_normalized() {
        assert_eq!(normalize("src/../database/seeders/mod.rs\n"), "database/seeders/mod.rs");
        assert_eq!(normalize("./a//b.rs"), "a/b.rs");
    }

    #[test]
    fn unlisted_files_fail_unless_exempt_or_excluded() {
        let listed = "src/lib.rs\nsrc/../database/seeders/mod.rs\n\n";
        let tracked = "src/lib.rs\ndatabase/seeders/mod.rs\nbuild.rs\ntests/api.rs\ncrates/x/src/a/tests.rs\n\
                       crates/x/tests/it.rs\ncrates/core/src/org_tests.rs\nsrc/main.rs\nREADME.md\nsrc/gen/hidden.rs\n";
        let problems = unmutated(listed, tracked, &["src/main.rs".to_owned()]);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("src/gen/hidden.rs: cargo-mutants does not see this file"));
    }

    #[test]
    fn check_reads_the_globs_and_reports() {
        let config = "exclude_globs = [\"src/main.rs\"]\n";
        assert_eq!(check("", "src/main.rs\n", config), Ok(()));
        assert_eq!(check("", "src/a.rs\n", config).map_err(|p| p.len()), Err(1));
        assert!(check("", "", "x = 1\n").is_err());
    }
}
