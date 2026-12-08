//! `cargo xtask conflicts`: merge conflicts between the open pull requests,
//! pairwise with `git merge-tree` (okf/ops/merge-conflicts.md). Declared with a
//! real `mod` line in `main.rs`, so that cargo-mutants sees it
//! (okf/architecture/patterns/registration-by-directory.md).

mod model;
mod shell;

pub use shell::run;

pub const USAGE: &str = "[--pr <n>] [--repo <owner/name>] [--config <file>] [--summary <file>]";

/// The command line options.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Options {
    pub pr: Option<u64>,
    pub repo: Option<String>,
    pub config: Option<String>,
    pub summary: Option<String>,
}

pub(super) fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .ok_or_else(|| format!("{flag} needs a value; usage: {USAGE}"))?
            .clone();
        match flag.as_str() {
            "--pr" => options.pr = Some(value.parse().map_err(|_| format!("--pr: `{value}` is no number"))?),
            "--repo" => options.repo = Some(value),
            "--config" => options.config = Some(value),
            "--summary" => options.summary = Some(value),
            _ => return Err(format!("unknown option {flag}; usage: {USAGE}")),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|&arg| arg.to_owned()).collect()
    }

    #[test]
    fn options_are_read() {
        let options = parse_options(&args(&[
            "--pr",
            "7",
            "--repo",
            "o/r",
            "--config",
            "c",
            "--summary",
            "s",
        ]));
        assert_eq!(
            options,
            Ok(Options {
                pr: Some(7),
                repo: Some("o/r".to_owned()),
                config: Some("c".to_owned()),
                summary: Some("s".to_owned()),
            })
        );
        assert_eq!(parse_options(&[]), Ok(Options::default()));
    }

    #[test]
    fn bad_options_fail() {
        assert!(parse_options(&args(&["--pr"])).is_err());
        assert!(parse_options(&args(&["--pr", "x"])).is_err());
        assert!(parse_options(&args(&["--nope", "1"])).is_err());
    }
}
