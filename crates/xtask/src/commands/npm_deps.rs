//! `cargo xtask npm-deps`: every dependency and override of each tracked
//! `package.json` is used (`crate::npm_deps`). The files searched are the
//! tracked source files below the `package.json`.

use crate::{npm_deps, read_file};

pub const USAGE: &str = "<files.txt>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let list = read_file(args.first().ok_or_else(|| vec![format!("usage: cargo xtask npm-deps {USAGE}")])?)?;
    let tracked: Vec<&str> = list.lines().filter(|path| !path.is_empty()).collect();
    let read = |path: &str| std::fs::read_to_string(path).ok().map(|text| (path.to_owned(), text));
    let sources: Vec<(String, String)> =
        tracked.iter().filter(|path| npm_deps::is_source(path)).filter_map(|path| read(path)).collect();
    let mut problems = Vec::new();
    for manifest_path in tracked.iter().filter(|path| path.rsplit('/').next() == Some("package.json")) {
        let dir = manifest_path.strip_suffix("package.json").unwrap_or_default();
        let manifest = read_file(manifest_path)?;
        let lock_path = format!("{dir}package-lock.json");
        let lock = tracked.contains(&lock_path.as_str()).then(|| read_file(&lock_path)).transpose()?;
        let package = npm_deps::Package {
            manifest_path,
            manifest: &manifest,
            lock: lock.as_deref(),
            sources: sources
                .iter()
                .filter(|(path, _)| path.starts_with(dir))
                .map(|(path, text)| (path.as_str(), text.as_str()))
                .collect(),
        };
        problems.extend(npm_deps::check(&package));
    }
    problems.is_empty().then_some(()).ok_or(problems)
}
