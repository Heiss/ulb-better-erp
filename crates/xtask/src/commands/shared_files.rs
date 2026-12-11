//! `cargo xtask shared-files`: a pull request edits no file that more than
//! `limit` of the last merges edited, unless it is listed (`crate::shared_files`).

use crate::{read_file, shared_files};

pub const USAGE: &str = "<history.txt> <name-status.txt> [shared-files.txt] [--base-config <file>] [--numstat <file>] [--owner-review]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask shared-files {USAGE}")];
    let mut positional = Vec::new();
    let mut base_config = None;
    let mut numstat = None;
    let mut owner_review = false;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--base-config" => base_config = Some(rest.next().ok_or_else(usage)?),
            "--numstat" => numstat = Some(rest.next().ok_or_else(usage)?),
            "--owner-review" => owner_review = true,
            _ => positional.push(arg),
        }
    }
    let parse = |path: &str| shared_files::parse_config(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")]);
    let config = parse(positional.get(2).map_or("shared-files.txt", |path| path.as_str()))?;
    let history = shared_files::parse_history(&read_file(positional.first().ok_or_else(usage)?)?);
    let edits = shared_files::parse_edits(&read_file(positional.get(1).ok_or_else(usage)?)?);
    for note in shared_files::unneeded(&config, &history) {
        eprintln!("note: {note}");
    }
    let growth = numstat
        .map(|path| read_file(path).map(|text| shared_files::parse_growth(&text)))
        .transpose()?;
    let mut problems = shared_files::check(&config, &history, &edits, growth.as_ref());
    if let Some(base) = base_config
        && !owner_review
    {
        problems.extend(shared_files::new_lines(&parse(base)?, &config));
    }
    problems.is_empty().then_some(()).ok_or(problems)
}
