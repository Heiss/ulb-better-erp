//! `cargo xtask check-classes`: every model under `src/` and `crates/`
//! (but `crates/xtask`) declares its information class (`crate::classes`).

use std::fs;
use std::path::Path;

pub const USAGE: &str = "";

pub fn run(_args: &[String]) -> Result<(), Vec<String>> {
    let mut files = Vec::new();
    for root in ["src", "crates"] {
        collect_rust_files(Path::new(root), &mut files).map_err(|error| vec![format!("{root}: {error}")])?;
    }
    files.sort();
    let problems = crate::classes::check(&files);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn collect_rust_files(dir: &Path, files: &mut Vec<(String, String)>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path == Path::new("crates/xtask") || path.ends_with("target") {
            continue;
        }
        if path.is_dir() {
            collect_rust_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push((path.display().to_string(), fs::read_to_string(&path)?));
        }
    }
    Ok(())
}
