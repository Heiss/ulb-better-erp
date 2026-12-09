//! The bundle graph from `okf/architecture/bundles.md`: the table "Feature
//! bundles" (columns "Bundle" and "Depends on") and the numbered list
//! "Build order" (`N. key, key, ... (comment)`). The page is the one source;
//! the queue fails when it cannot read it.

use super::model::{BundleInfo, LAST_WAVE};
use std::collections::{BTreeMap, BTreeSet};

/// The key of the core: every bundle may depend on it; it has no dependency.
pub const CORE: &str = "core";

pub(super) fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|cell| cell.trim().to_owned()).collect()
}

/// The lines of the section that starts with the heading `title`, up to the next `# ` heading.
pub(super) fn section<'a>(text: &'a str, title: &str) -> Result<Vec<&'a str>, String> {
    let mut lines = text.lines().skip_while(|line| !line.starts_with(&format!("# {title}")));
    if lines.next().is_none() {
        return Err(format!("section `# {title}` not found"));
    }
    Ok(lines.take_while(|line| !line.starts_with("# ")).collect())
}

pub(super) fn column(header: &[String], name: &str) -> Result<usize, String> {
    header
        .iter()
        .position(|cell| cell == name)
        .ok_or_else(|| format!("table has no column `{name}`"))
}

/// The dependencies by bundle key from the table "Feature bundles".
fn dependencies(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let rows: Vec<Vec<String>> = section(text, "Feature bundles")?
        .into_iter()
        .filter(|line| line.trim_start().starts_with('|'))
        .map(cells)
        .collect();
    let header = rows.first().ok_or("table `Feature bundles` not found")?;
    let (key_at, deps_at) = (column(header, "Bundle")?, column(header, "Depends on")?);
    let mut graph = BTreeMap::new();
    for row in rows.iter().skip(2) {
        let key = row.get(key_at).ok_or("row without `Bundle`")?.clone();
        let deps = row.get(deps_at).ok_or("row without `Depends on`")?;
        let deps = deps
            .split(',')
            .map(str::trim)
            .filter(|dep| !dep.is_empty() && *dep != "-")
            .map(str::to_owned)
            .collect();
        if graph.insert(key.clone(), deps).is_some() {
            return Err(format!("bundle `{key}` is listed twice"));
        }
    }
    Ok(graph)
}

/// The build-order step of each bundle from the list "Build order".
fn waves(text: &str) -> Result<BTreeMap<String, u8>, String> {
    let mut found = BTreeMap::new();
    for line in section(text, "Build order")? {
        let Some((number, rest)) = line.split_once(". ") else {
            continue;
        };
        let Ok(step) = number.trim().parse::<u8>() else {
            continue;
        };
        if !(1..LAST_WAVE).contains(&step) {
            return Err(format!("build-order step {step} is outside 1 to {}", LAST_WAVE - 1));
        }
        let keys = rest.split_once(" (").map_or(rest, |(keys, _)| keys);
        for key in keys.split(',').map(str::trim).filter(|key| !key.is_empty()) {
            if found.insert(key.to_owned(), step).is_some() {
                return Err(format!("bundle `{key}` is in the build order twice"));
            }
        }
    }
    Ok(found)
}

/// The key rule of `ulb_core::resolve`: 4 to 32 characters of a-z, 0-9 or '-'.
/// Checked here too, so that a bad key fails in CI before a crate exists.
fn check_keys(graph: &BTreeMap<String, BundleInfo>) -> Result<(), String> {
    let valid = |key: &str| {
        (4..=32).contains(&key.len())
            && key
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    };
    match graph.keys().find(|key| !valid(key)) {
        Some(key) => Err(format!(
            "bundle key `{key}` must be 4 to 32 characters of a-z, 0-9 or '-'"
        )),
        None => Ok(()),
    }
}

/// Fails on a missing dependency or a cycle; Kahn's algorithm.
fn check_acyclic(graph: &BTreeMap<String, BundleInfo>) -> Result<(), String> {
    for (key, info) in graph {
        if let Some(missing) = info.depends_on.iter().find(|dep| !graph.contains_key(*dep)) {
            return Err(format!("bundle `{key}` depends on unknown `{missing}`"));
        }
    }
    let mut done: BTreeSet<&str> = BTreeSet::new();
    while done.len() < graph.len() {
        let ready: Vec<&str> = graph
            .iter()
            .filter(|(key, info)| {
                !done.contains(key.as_str()) && info.depends_on.iter().all(|dep| done.contains(dep.as_str()))
            })
            .map(|(key, _)| key.as_str())
            .collect();
        if ready.is_empty() {
            let rest: Vec<&str> = graph
                .keys()
                .map(String::as_str)
                .filter(|key| !done.contains(key))
                .collect();
            return Err(format!("dependency cycle among {}", rest.join(", ")));
        }
        done.extend(ready);
    }
    Ok(())
}

/// Fails when a bundle comes in an earlier wave than one of its dependencies.
fn check_order(graph: &BTreeMap<String, BundleInfo>) -> Result<(), String> {
    for (key, info) in graph {
        for dep in &info.depends_on {
            let dep_wave = graph.get(dep).map_or(0, |other| other.wave);
            if dep_wave > info.wave {
                return Err(format!(
                    "bundle `{key}` (step {}) is built before its dependency `{dep}` (step {dep_wave})",
                    info.wave
                ));
            }
        }
    }
    Ok(())
}

/// Reads the bundle graph from the text of `okf/architecture/bundles.md`.
///
/// # Errors
///
/// A missing section, table or column, a duplicate, a bundle outside the
/// build order, an unknown dependency, a cycle, or a bundle built before its
/// dependency.
pub fn parse(text: &str) -> Result<BTreeMap<String, BundleInfo>, String> {
    let deps = dependencies(text)?;
    let mut steps = waves(text)?;
    let core_step = steps.remove(CORE).unwrap_or(1);
    let mut graph = BTreeMap::from([(
        CORE.to_owned(),
        BundleInfo {
            depends_on: vec![],
            wave: core_step,
        },
    )]);
    for (key, depends_on) in deps {
        let wave = steps
            .remove(&key)
            .ok_or_else(|| format!("bundle `{key}` is not in the build order"))?;
        graph.insert(key, BundleInfo { depends_on, wave });
    }
    if let Some(extra) = steps.keys().next() {
        return Err(format!("build order names `{extra}`, which is no bundle"));
    }
    check_keys(&graph)?;
    check_acyclic(&graph)?;
    check_order(&graph)?;
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "# Rules\n\n| Bundle | x |\n\n# Feature bundles\n\n\
| # | Bundle | Depends on |\n|---|---|---|\n| 1 | gitlab-sync | core |\n| 2 | work-items | gitlab-sync |\n\
| 3 | chat | - |\n\ntext\n\n# Build order\n\nintro.\n\n1. core, gitlab-sync, work-items (Jira, core flow)\n2. chat\n\nFormat: 3 words.\n";

    fn info(deps: &[&str], wave: u8) -> BundleInfo {
        BundleInfo {
            depends_on: deps.iter().map(|dep| (*dep).to_owned()).collect(),
            wave,
        }
    }

    #[test]
    fn parses_table_and_build_order() {
        let graph = parse(PAGE).unwrap();
        assert_eq!(graph.len(), 4);
        assert_eq!(graph["core"], info(&[], 1));
        assert_eq!(graph["gitlab-sync"], info(&["core"], 1));
        assert_eq!(graph["work-items"], info(&["gitlab-sync"], 1));
        assert_eq!(graph["chat"], info(&[], 2));
    }

    #[test]
    fn core_defaults_to_the_first_wave() {
        let page = PAGE
            .replace("1. core, gitlab-sync", "1. gitlab-sync")
            .replace("2. chat", "3. chat");
        let graph = parse(&page).unwrap();
        assert_eq!(graph["core"], info(&[], 1));
        assert_eq!(graph["chat"], info(&[], 3));
    }

    #[test]
    fn reports_broken_pages() {
        let cases = [
            (
                PAGE.replace("# Feature bundles", "# Bundles"),
                "section `# Feature bundles` not found",
            ),
            (
                PAGE.replace("# Build order", "# Order"),
                "section `# Build order` not found",
            ),
            (
                PAGE.replace("| Depends on |", "| Needs |"),
                "table has no column `Depends on`",
            ),
            (
                PAGE.replace("2. chat", "2. chat, chat"),
                "bundle `chat` is in the build order twice",
            ),
            (
                PAGE.replace("2. chat", "2. other"),
                "bundle `chat` is not in the build order",
            ),
            (
                PAGE.replace("2. chat", "2. chat, other"),
                "build order names `other`, which is no bundle",
            ),
        ];
        for (page, expected) in cases {
            assert_eq!(parse(&page), Err(expected.to_owned()), "{expected}");
        }
    }

    #[test]
    fn reports_broken_graphs() {
        let cases = [
            (
                PAGE.replace("| 3 | chat | - |", "| 3 | chat | wiki |"),
                "bundle `chat` depends on unknown `wiki`",
            ),
            (
                PAGE.replace("| gitlab-sync | core |", "| gitlab-sync | work-items |"),
                "dependency cycle among gitlab-sync, work-items",
            ),
            (
                PAGE.replace("| 3 | chat | - |", "| 3 | gitlab-sync | - |"),
                "bundle `gitlab-sync` is listed twice",
            ),
            (
                PAGE.replace("1. core, gitlab-sync, work-items", "1. core, gitlab-sync, chat")
                    .replace("2. chat", "2. work-items")
                    .replace("| 3 | chat | - |", "| 3 | chat | work-items |"),
                "bundle `chat` (step 1) is built before its dependency `work-items` (step 2)",
            ),
            (
                PAGE.replace("2. chat", "9. chat"),
                "build-order step 9 is outside 1 to 8",
            ),
        ];
        for (page, expected) in cases {
            assert_eq!(parse(&page), Err(expected.to_owned()), "{expected}");
        }
    }

    #[test]
    fn bundle_keys_follow_the_core_rule() {
        for key in ["crm", "Chat", "chat_x", "abcdefghijklmnopqrstuvwxyz0123456"] {
            let page = PAGE
                .replace("| chat |", &format!("| {key} |"))
                .replace("2. chat", &format!("2. {key}"));
            let expected = format!("bundle key `{key}` must be 4 to 32 characters of a-z, 0-9 or '-'");
            assert_eq!(parse(&page), Err(expected));
        }
        let longest = "abcdefghijklmnopqrstuvwxyz012345";
        let page = PAGE
            .replace("| chat |", &format!("| {longest} |"))
            .replace("2. chat", &format!("2. {longest}"));
        assert_eq!(parse(&page).map(|graph| graph.len()), Ok(4));
    }

    #[test]
    fn a_missing_table_is_reported() {
        let page = "# Feature bundles\n\nnone\n\n# Build order\n\n1. core\n";
        assert_eq!(parse(page), Err("table `Feature bundles` not found".to_owned()));
    }

    #[test]
    fn the_real_page_is_a_valid_graph() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../okf/architecture/bundles.md"
        ))
        .unwrap();
        let graph = parse(&text).unwrap();
        assert!(graph.len() > 20, "{} bundles", graph.len());
        assert_eq!(graph["core"].wave, 1);
        assert!(
            graph
                .values()
                .all(|info| info.depends_on.iter().all(|dep| graph[dep].wave <= info.wave))
        );
    }
}
