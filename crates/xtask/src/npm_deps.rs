//! `cargo xtask npm-deps`: every npm dependency and override of a tracked
//! `package.json` is used.
//!
//! Found 2026-12-09 (issue #121): the skeleton's packages `vgpu` and
//! `@vgpu/wgsl` stayed in `package.json` after their only user, the welcome
//! page, was removed, and the override for `@modelcontextprotocol/server`
//! outlived the package that pulled it in. Nothing failed, so nothing showed
//! it. A dependency counts as used when
//!
//! * a source file in the package's directory names it as a quoted module
//!   specifier, `'name'` or `'name/…'` (imports, CSS `@import`, `types` in a
//!   `tsconfig.json`), or
//! * a script of the package runs its command ([`BINS`], else the name after
//!   the scope), or
//! * it is a peer dependency of another direct dependency, per the lock
//!   file (`react-dom` for `@inertiajs/react`), or
//! * it is `@types/x` and `x` is a used dependency, or `"x"` is quoted in a `tsconfig`.
//!
//! An override counts as used when its package is in the `package-lock.json`
//! next to the `package.json`.

use serde_json::Value;

/// Packages whose command differs from their name.
pub const BINS: [(&str, &str); 3] = [
    ("typescript", "tsc"),
    ("vite-plus", "vp"),
    ("@playwright/test", "playwright"),
];

/// The fields of `package.json` that list dependencies.
pub const DEPENDENCY_FIELDS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// File extensions searched for module specifiers.
pub const SOURCE_EXTENSIONS: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "mjs", "cjs", "css"];

/// One npm package directory: its `package.json`, its lock file if tracked,
/// and the tracked files below it (path relative to the repository, text).
#[derive(Debug)]
pub struct Package<'a> {
    /// Path of the `package.json`.
    pub manifest_path: &'a str,
    /// Text of the `package.json`.
    pub manifest: &'a str,
    /// Text of the `package-lock.json` next to it.
    pub lock: Option<&'a str>,
    /// Source files and `tsconfig*.json` of the package's directory.
    pub sources: Vec<(&'a str, &'a str)>,
}

/// The command a package installs.
fn bin(name: &str) -> &str {
    BINS.iter()
        .find(|(package, _)| *package == name)
        .map_or_else(|| name.rsplit('/').next().unwrap_or(name), |(_, bin)| bin)
}

/// Whether `text` quotes `name` as a module specifier.
fn quotes_specifier(text: &str, name: &str) -> bool {
    ['\'', '"']
        .iter()
        .any(|quote| text.contains(&format!("{quote}{name}{quote}")) || text.contains(&format!("{quote}{name}/")))
}

/// Whether a script runs `command` as a word.
fn runs(scripts: &[String], command: &str) -> bool {
    scripts.iter().any(|script| {
        script
            .split(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | '&' | '|' | ';' | '(' | ')'))
            .any(|word| word == command)
    })
}

/// The names of an object field of `manifest`, in order.
fn keys(manifest: &Value, field: &str) -> Vec<String> {
    manifest
        .get(field)
        .and_then(Value::as_object)
        .map(|object| object.keys().cloned().collect())
        .unwrap_or_default()
}

/// One line per unused dependency or override of `package`.
#[must_use]
pub fn check(package: &Package<'_>) -> Vec<String> {
    let path = package.manifest_path;
    let manifest: Value = match serde_json::from_str(package.manifest) {
        Ok(value) => value,
        Err(error) => return vec![format!("{path}: not JSON: {error}")],
    };
    let lock: Value = package
        .lock
        .and_then(|lock| serde_json::from_str(lock).ok())
        .unwrap_or_default();
    let locked: Vec<&String> = lock
        .get("packages")
        .and_then(Value::as_object)
        .map(|packages| packages.keys().collect())
        .unwrap_or_default();
    let mut problems: Vec<String> = unused_dependencies(package, &manifest, &lock)
        .into_iter()
        .map(|(field, name)| {
            format!("{path}: {field} `{name}` is not used: no source file imports it and no script runs it; remove it")
        })
        .collect();
    for name in keys(&manifest, "overrides") {
        let suffix = format!("node_modules/{name}");
        if !locked
            .iter()
            .any(|key| *key == &suffix || key.ends_with(&format!("/{suffix}")))
        {
            problems.push(format!(
                "{path}: override `{name}` is not used: the package is not in package-lock.json; remove it"
            ));
        }
    }
    problems
}

/// The direct dependencies (field, name) of `manifest` that nothing uses.
fn unused_dependencies(package: &Package<'_>, manifest: &Value, lock: &Value) -> Vec<(&'static str, String)> {
    let scripts: Vec<String> = manifest
        .get("scripts")
        .and_then(Value::as_object)
        .map(|object| object.values().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let direct: Vec<(&'static str, String)> = DEPENDENCY_FIELDS
        .iter()
        .flat_map(|field| keys(manifest, field).into_iter().map(move |name| (*field, name)))
        .collect();
    let peers: Vec<String> = direct
        .iter()
        .filter_map(|(_, name)| lock.get("packages")?.get(format!("node_modules/{name}")))
        .flat_map(|entry| keys(entry, "peerDependencies"))
        .collect();
    let used = |name: &str| {
        package.sources.iter().any(|(_, text)| quotes_specifier(text, name))
            || runs(&scripts, bin(name))
            || peers.iter().any(|peer| peer == name)
    };
    let in_tsconfig = |name: &str| {
        package
            .sources
            .iter()
            .any(|(file, text)| is_tsconfig(file) && text.contains(&format!("\"{name}\"")))
    };
    direct
        .iter()
        .filter(|(_, name)| match name.strip_prefix("@types/") {
            Some(target) => {
                let follows = direct.iter().any(|(_, other)| other == target) && used(target);
                !follows && !in_tsconfig(target)
            }
            None => !used(name),
        })
        .cloned()
        .collect()
}

/// Whether `path` is a TypeScript config.
fn is_tsconfig(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.starts_with("tsconfig")
        && std::path::Path::new(file)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

/// Whether `path` is searched for module specifiers.
#[must_use]
pub fn is_source(path: &str) -> bool {
    is_tsconfig(path)
        || path
            .rsplit_once('.')
            .is_some_and(|(_, ext)| SOURCE_EXTENSIONS.contains(&ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package<'a>(manifest: &'a str, lock: Option<&'a str>, sources: Vec<(&'a str, &'a str)>) -> Package<'a> {
        Package {
            manifest_path: "package.json",
            manifest,
            lock,
            sources,
        }
    }

    #[test]
    fn an_imported_dependency_is_used() {
        let manifest = r#"{"dependencies": {"react": "1", "@inertiajs/vite": "1"}}"#;
        let sources = vec![
            ("a.tsx", "import React from 'react';"),
            ("vite.config.ts", "import inertia from \"@inertiajs/vite/plugin\";"),
        ];
        assert_eq!(check(&package(manifest, None, sources)), Vec::<String>::new());
    }

    #[test]
    fn a_dependency_nobody_imports_is_reported() {
        let manifest = r#"{"dependencies": {"vgpu": "1"}, "devDependencies": {"@vgpu/wgsl": "1"}}"#;
        // `'@vgpu/x'` does not use `vgpu`; a name inside a longer one does not count.
        let sources = vec![("a.ts", "import x from '@vgpu/x'; const s = 'vgpu-like';")];
        let problems = check(&package(manifest, None, sources));
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("dependencies `vgpu`"));
        assert!(problems[1].contains("devDependencies `@vgpu/wgsl`"));
    }

    #[test]
    fn a_css_import_and_a_tsconfig_type_count() {
        let manifest = r#"{"dependencies": {"tailwindcss": "1", "vite": "1"}}"#;
        let sources = vec![
            ("app.css", "@import 'tailwindcss';"),
            ("tsconfig.json", r#"{"types": ["vite/client"]}"#),
        ];
        assert_eq!(check(&package(manifest, None, sources)), Vec::<String>::new());
    }

    #[test]
    fn a_script_command_counts_also_under_another_name() {
        let manifest = r#"{"scripts": {"dev": "concurrently \"vp dev\"", "t": "tsc --noEmit"},
            "devDependencies": {"concurrently": "1", "vite-plus": "1", "typescript": "1", "nodemon": "1"}}"#;
        let problems = check(&package(manifest, None, Vec::new()));
        assert_eq!(
            problems,
            vec![
                "package.json: devDependencies `nodemon` is not used: no source file imports it and no script runs it; remove it"
            ]
        );
    }

    #[test]
    fn types_follow_their_package_or_a_tsconfig_entry() {
        let manifest =
            r#"{"devDependencies": {"@types/react": "1", "react": "1", "@types/node": "1", "@types/lodash": "1"}}"#;
        let sources = vec![
            ("a.tsx", "import 'react';"),
            ("tsconfig.json", r#"{"types": ["node"]}"#),
        ];
        let problems = check(&package(manifest, None, sources));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("`@types/lodash`"));
    }

    #[test]
    fn a_quoted_type_name_outside_a_tsconfig_does_not_count() {
        let manifest = r#"{"devDependencies": {"@types/node": "1"}}"#;
        let sources = vec![("a.ts", r#"const runtime = "node";"#)];
        assert_eq!(check(&package(manifest, None, sources)).len(), 1);
    }

    #[test]
    fn an_override_needs_its_package_in_the_lock() {
        let manifest = r#"{"overrides": {"vite": "2", "@modelcontextprotocol/server": "2.5.0"}}"#;
        let lock = r#"{"packages": {"node_modules/vite": {}, "node_modules/vite-plus": {}}}"#;
        let problems = check(&package(manifest, Some(lock), Vec::new()));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("override `@modelcontextprotocol/server`"));
        assert_eq!(
            check(&package(r#"{"overrides": {"vite": "2"}}"#, None, Vec::new())).len(),
            1
        );
    }

    #[test]
    fn a_peer_of_a_direct_dependency_is_used() {
        let manifest = r#"{"dependencies": {"@inertiajs/react": "1", "react-dom": "1", "@types/react-dom": "1", "left-pad": "1"}}"#;
        let lock = r#"{"packages": {"node_modules/@inertiajs/react": {"peerDependencies": {"react-dom": "^19"}},
            "node_modules/left-pad": {}, "node_modules/deep/node_modules/x": {"peerDependencies": {"left-pad": "1"}}}}"#;
        let sources = vec![("app.tsx", "import { createInertiaApp } from '@inertiajs/react';")];
        let problems = check(&package(manifest, Some(lock), sources));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("`left-pad`"));
    }

    #[test]
    fn invalid_json_is_reported() {
        assert!(check(&package("{", None, Vec::new()))[0].contains("not JSON"));
    }

    #[test]
    fn sources_are_scripts_styles_and_tsconfigs() {
        for path in [
            "a.ts",
            "b/c.tsx",
            "app.css",
            "x.mjs",
            "tsconfig.json",
            "e2e/tsconfig.node.json",
        ] {
            assert!(is_source(path), "{path}");
        }
        for path in ["package.json", "package-lock.json", "a.md", "a.rs", "README", "x.json"] {
            assert!(!is_source(path), "{path}");
        }
    }

    #[test]
    fn bins_use_the_table_or_the_unscoped_name() {
        assert_eq!(bin("typescript"), "tsc");
        assert_eq!(bin("@scope/tool"), "tool");
        assert_eq!(bin("nodemon"), "nodemon");
    }
}
