use std::fmt::Write as _;
use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    changelog();
}

/// Embeds `CHANGELOG.md`, `VERSION` and the fragments of `changes/` for the
/// view "Änderungen" (#175, okf/architecture/changelog.md): the scratch
/// image has no files to read, and the text always matches the code.
fn changelog() {
    for path in ["CHANGELOG.md", "VERSION", "changes"] {
        println!("cargo::rerun-if-changed={path}");
    }
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = Path::new(&root);
    let include = |path: &Path| format!("include_str!({:?})", path.display().to_string());
    let optional = |name: &str| {
        let path = root.join(name);
        if path.is_file() {
            format!("Some({})", include(&path))
        } else {
            "None".to_owned()
        }
    };
    let mut fragments: Vec<String> = std::fs::read_dir(root.join("changes"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.ends_with(".md") && name != "README.md")
                .collect()
        })
        .unwrap_or_default();
    fragments.sort();
    let mut out = String::new();
    let _ = writeln!(out, "pub const CHANGELOG: Option<&str> = {};", optional("CHANGELOG.md"));
    let _ = writeln!(out, "pub const VERSION: Option<&str> = {};", optional("VERSION"));
    out.push_str("pub const FRAGMENTS: &[(&str, &str)] = &[\n");
    for name in &fragments {
        let _ = writeln!(out, "    ({name:?}, {}),", include(&root.join("changes").join(name)));
    }
    out.push_str("];\n");
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("changelog_sources.rs");
    std::fs::write(target, out).expect("write changelog_sources.rs");
}
