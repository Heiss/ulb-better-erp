//! Pure parsing of `CHANGELOG.md` and of the fragments in `changes/` into
//! the data the view and `core.changelog.list` serve. The format is written
//! by `cargo xtask release-prepare` and checked by `cargo xtask check-changes`.

use serde::Serialize;

/// Kinds in their order, with their section heading.
pub const KINDS: [(&str, &str); 3] = [("neu", "Neu"), ("geändert", "Geändert"), ("behoben", "Behoben")];

/// Prefix of the reason line under an entry of `CHANGELOG.md`.
const REASON_PREFIX: &str = "  Warum: ";

/// One change: what and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// What changed, one line.
    pub text: String,
    /// Why it changed; `None` only in text released before CHG-01.
    pub reason: Option<String>,
}

/// The entries of one kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Group {
    /// `neu`, `geändert` or `behoben`.
    pub kind: &'static str,
    /// The entries in file-name order.
    pub entries: Vec<Entry>,
}

/// One version, or the coming one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Version {
    /// Stable key, for "seen": the version, or `unreleased-<hash>` for the
    /// coming one (changes whenever a fragment changes).
    pub id: String,
    /// `YY.M.MICRO`; `None` for the coming version.
    pub version: Option<String>,
    /// Release date `YYYY-MM-DD`; `None` for the coming version.
    pub date: Option<String>,
    /// Groups in the order Neu, Geändert, Behoben; empty ones left out.
    pub groups: Vec<Group>,
}

/// The whole changelog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changelog {
    /// The version this build is (`VERSION`); `None` outside a release.
    pub current: Option<String>,
    /// Newest first; the coming version, if any, before all released ones.
    pub versions: Vec<Version>,
}

/// Parses `changelog` and the `fragments` (file name, content) of a build
/// whose `VERSION` file holds `version`.
#[must_use]
pub fn changelog(changelog: &str, version: Option<&str>, fragments: &[(&str, &str)]) -> Changelog {
    let mut versions: Vec<Version> = coming(fragments).into_iter().collect();
    versions.extend(released(changelog));
    Changelog {
        current: version
            .map(str::trim)
            .filter(|version| !version.is_empty())
            .map(str::to_owned),
        versions,
    }
}

/// The sections `## <version> (<date>)` of `CHANGELOG.md`.
#[must_use]
pub fn released(text: &str) -> Vec<Version> {
    let mut versions: Vec<Version> = Vec::new();
    let mut kind: Option<&'static str> = None;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let (version, date) = match heading.split_once(" (") {
                Some((version, date)) => (version.trim(), Some(date.trim_end_matches(')').trim().to_owned())),
                None => (heading.trim(), None),
            };
            versions.push(Version {
                id: version.to_owned(),
                version: Some(version.to_owned()),
                date,
                groups: Vec::new(),
            });
            kind = None;
        } else if let Some(heading) = line.strip_prefix("### ") {
            kind = KINDS
                .iter()
                .find(|(_, title)| *title == heading.trim())
                .map(|(kind, _)| *kind);
        } else if let (Some(text), Some(current), Some(kind)) = (line.strip_prefix("- "), versions.last_mut(), kind) {
            push(
                current,
                kind,
                Entry {
                    text: text.trim().to_owned(),
                    reason: None,
                },
            );
        } else if let (Some(reason), Some(current)) = (line.strip_prefix(REASON_PREFIX), versions.last_mut())
            && let Some(entry) = current.groups.last_mut().and_then(|group| group.entries.last_mut())
        {
            entry.reason = Some(reason.trim().to_owned());
        }
    }
    versions
}

fn push(version: &mut Version, kind: &'static str, entry: Entry) {
    match version.groups.iter_mut().find(|group| group.kind == kind) {
        Some(group) => group.entries.push(entry),
        None => version.groups.push(Group {
            kind,
            entries: vec![entry],
        }),
    }
}

/// The coming version from the fragments; `None` without fragments.
#[must_use]
pub fn coming(fragments: &[(&str, &str)]) -> Option<Version> {
    let mut sorted: Vec<&(&str, &str)> = fragments.iter().collect();
    sorted.sort_by_key(|(name, _)| *name);
    let mut version = Version {
        id: String::new(),
        version: None,
        date: None,
        groups: Vec::new(),
    };
    let mut hash = Fnv::default();
    for (name, content) in sorted {
        hash.write(name);
        hash.write(content);
        if let Some((kind, entry)) = fragment(content) {
            push(&mut version, kind, entry);
        }
    }
    if version.groups.is_empty() {
        return None;
    }
    version
        .groups
        .sort_by_key(|group| KINDS.iter().position(|(kind, _)| *kind == group.kind));
    version.id = format!("unreleased-{:016x}", hash.0);
    Some(version)
}

/// Kind and entry of one fragment; `None` when it has no front matter or no
/// known `art` (`cargo xtask check-changes` refuses those in CI).
#[must_use]
pub fn fragment(content: &str) -> Option<(&'static str, Entry)> {
    let rest = content.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let field = |key: &str| {
        rest[..end]
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.trim() == key)
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
    };
    let kind = KINDS
        .iter()
        .map(|(kind, _)| *kind)
        .find(|kind| field("art") == Some(*kind))?;
    let body = rest[end + 4..].split_whitespace().collect::<Vec<_>>().join(" ");
    if body.is_empty() {
        return None;
    }
    Some((
        kind,
        Entry {
            text: body,
            reason: field("warum").map(str::to_owned),
        },
    ))
}

/// FNV-1a, 64 bit: a stable hash across builds (std's hasher is seeded).
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn write(&mut self, text: &str) {
        for byte in text.bytes().chain([0]) {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str, reason: Option<&str>) -> Entry {
        Entry {
            text: text.to_owned(),
            reason: reason.map(str::to_owned),
        }
    }

    const CHANGELOG: &str = "# Änderungen\n\n## 26.12.2 (2026-12-10)\n\n### Neu\n\n- Erstes.\n  Warum: Grund eins.\n- Zweites.\n  Warum: Grund zwei.\n\n### Behoben\n\n- Fix.\n  Warum: Grund drei.\n\n## 26.12.1 (2026-12-09)\n\n### Geändert\n\n- Alt ohne Grund.\n";

    #[test]
    fn released_sections_with_reasons() {
        let versions = released(CHANGELOG);
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].id, "26.12.2");
        assert_eq!(versions[0].version.as_deref(), Some("26.12.2"));
        assert_eq!(versions[0].date.as_deref(), Some("2026-12-10"));
        assert_eq!(
            versions[0].groups,
            vec![
                Group {
                    kind: "neu",
                    entries: vec![
                        entry("Erstes.", Some("Grund eins.")),
                        entry("Zweites.", Some("Grund zwei."))
                    ]
                },
                Group {
                    kind: "behoben",
                    entries: vec![entry("Fix.", Some("Grund drei."))]
                },
            ]
        );
        assert_eq!(
            versions[1].groups,
            vec![Group {
                kind: "geändert",
                entries: vec![entry("Alt ohne Grund.", None)]
            }]
        );
    }

    #[test]
    fn released_ignores_lines_outside_a_known_section() {
        let text = "# Änderungen\n- vor jeder Version\n  Warum: nichts.\n## 26.12.1\n### Sonstiges\n- unbekannt\n### Neu\n- bekannt\n";
        let versions = released(text);
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].date, None);
        assert_eq!(
            versions[0].groups,
            vec![Group {
                kind: "neu",
                entries: vec![entry("bekannt", None)]
            }]
        );
        assert_eq!(released(""), Vec::new());
    }

    #[test]
    fn fragments_become_the_coming_version_in_kind_and_name_order() {
        let fragments = [
            ("b.md", "---\nart: neu\nwarum: Grund b.\n---\n\nZweites\nNeues.\n"),
            ("z.md", "---\nart: behoben\nwarum: Grund z.\n---\nFix.\n"),
            (
                "a.md",
                "---\nart: neu\nwarum: Grund a: mit Doppelpunkt.\n---\nErstes.\n",
            ),
            ("m.md", "---\nart: geändert\n---\nOhne Grund.\n"),
            ("x.md", "kein front matter"),
            ("y.md", "---\nart: unbekannt\n---\nx\n"),
            ("e.md", "---\nart: neu\n---\n   \n"),
        ];
        let version = coming(&fragments).unwrap();
        assert!(
            version.id.starts_with("unreleased-") && version.id.len() == 27,
            "{}",
            version.id
        );
        assert_eq!(version.version, None);
        assert_eq!(
            version.groups,
            vec![
                Group {
                    kind: "neu",
                    entries: vec![
                        entry("Erstes.", Some("Grund a: mit Doppelpunkt.")),
                        entry("Zweites Neues.", Some("Grund b."))
                    ]
                },
                Group {
                    kind: "geändert",
                    entries: vec![entry("Ohne Grund.", None)]
                },
                Group {
                    kind: "behoben",
                    entries: vec![entry("Fix.", Some("Grund z."))]
                },
            ]
        );
    }

    #[test]
    fn the_coming_id_is_stable_and_follows_the_content() {
        let one = [("a.md", "---\nart: neu\n---\nA.\n")];
        let same = coming(&one).unwrap().id;
        assert_eq!(coming(&one).unwrap().id, same);
        assert_eq!(same, "unreleased-f23cc1ba0f58e5b5");
        let changed = [("a.md", "---\nart: neu\n---\nB.\n")];
        assert_ne!(coming(&changed).unwrap().id, same);
        let renamed = [("b.md", "---\nart: neu\n---\nA.\n")];
        assert_ne!(coming(&renamed).unwrap().id, same);
    }

    #[test]
    fn no_fragments_no_coming_version() {
        assert_eq!(coming(&[]), None);
        assert_eq!(coming(&[("x.md", "nichts")]), None);
    }

    #[test]
    fn the_whole_changelog_puts_the_coming_version_first() {
        let log = changelog(CHANGELOG, Some("26.12.2\n"), &[("a.md", "---\nart: neu\n---\nA.\n")]);
        assert_eq!(log.current.as_deref(), Some("26.12.2"));
        let ids: Vec<&str> = log
            .versions
            .iter()
            .map(|version| version.version.as_deref().unwrap_or("-"))
            .collect();
        assert_eq!(ids, ["-", "26.12.2", "26.12.1"]);
        assert_eq!(changelog("", Some("  "), &[]).current, None);
        assert_eq!(changelog("", None, &[]).versions, Vec::new());
    }
}
