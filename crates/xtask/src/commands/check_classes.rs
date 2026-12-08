//! `cargo xtask check-classes`: every model under `src/` and `crates/`
//! (but `crates/xtask`) declares its information class (`crate::classes`).

use std::fs;
use std::path::Path;

pub const USAGE: &str = "";

pub fn run(_args: &[String]) -> Result<(), Vec<String>> {
    check_tree(Path::new("."))
}

/// Checks the Rust files below `root`; paths in findings are relative to it.
fn check_tree(root: &Path) -> Result<(), Vec<String>> {
    let mut files = Vec::new();
    for dir in ["src", "crates"] {
        collect_rust_files(root, Path::new(dir), &mut files).map_err(|error| vec![format!("{dir}: {error}")])?;
    }
    files.sort();
    let problems = crate::classes::check(&files);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn collect_rust_files(root: &Path, dir: &Path, files: &mut Vec<(String, String)>) -> std::io::Result<()> {
    for entry in fs::read_dir(root.join(dir))? {
        let relative = dir.join(entry?.file_name());
        let path = root.join(&relative);
        if relative == Path::new("crates/xtask") || relative.ends_with("target") {
            continue;
        }
        if path.is_dir() {
            collect_rust_files(root, &relative, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push((relative.display().to_string(), fs::read_to_string(&path)?));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_tree;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-check-classes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().expect("a file has a parent")).expect("create dir");
            fs::write(path, text).expect("write file");
        }
        root
    }

    #[test]
    fn walks_src_and_crates_but_not_xtask_or_target() {
        let model = "#[model]\nstruct M;";
        let root = tree(
            "walk",
            &[
                ("src/models/a.rs", "#[model]\npub struct A;"),
                ("src/models/b.rs", "#[model]\npub struct B;\nimpl Classified for B {}"),
                ("src/notes.md", model),
                ("crates/bundles/wiki/src/page.rs", "#[model]\nstruct Page;"),
                ("crates/xtask/src/x.rs", model),
                ("crates/core/target/debug/gen.rs", model),
            ],
        );
        let found = check_tree(&root);
        fs::remove_dir_all(&root).expect("clean up");
        let problems = found.expect_err("two models lack a class");
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].starts_with("crates/bundles/wiki/src/page.rs: model `Page`"));
        assert!(problems[1].starts_with("src/models/a.rs: model `A`"));
    }

    #[test]
    fn a_clean_tree_passes_and_a_missing_one_fails() {
        let root = tree("clean", &[("src/lib.rs", "pub fn f() {}"), ("crates/core/src/lib.rs", "")]);
        let clean = check_tree(&root);
        fs::remove_dir_all(&root).expect("clean up");
        assert_eq!(clean, Ok(()));
        let missing = check_tree(Path::new("/nonexistent-xtask-root"));
        assert!(missing.is_err_and(|problems| problems[0].starts_with("src: ")));
    }
}
