//! Licence policy for npm production dependencies (#183, `okf/ops/ci.md`):
//! the same `allow` list as `cargo deny check licenses` in `deny.toml`, plus
//! the exceptions with their reason in `npm-licenses.txt`.

use serde_json::Value;

/// The `allow` list of the `[licenses]` table of `deny.toml`.
///
/// A small reader for exactly this shape (`allow = [ "id", ... ]`, one
/// array, comments allowed), so the xtask needs no TOML crate.
///
/// # Errors
///
/// Fails when the table or its `allow` array is missing or empty.
pub fn allow_list(deny_toml: &str) -> Result<Vec<String>, String> {
    let mut in_table = false;
    let mut in_array = false;
    let mut allow = Vec::new();
    for line in deny_toml.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') && !in_array {
            in_table = line == "[licenses]";
            continue;
        }
        if !in_table {
            continue;
        }
        let rest = if in_array {
            line
        } else if let Some(value) = line
            .strip_prefix("allow")
            .map(str::trim_start)
            .and_then(|rest| rest.strip_prefix('='))
        {
            in_array = true;
            value.trim_start().strip_prefix('[').unwrap_or(value)
        } else {
            continue;
        };
        let (items, closed) = rest.split_once(']').map_or((rest, false), |(items, _)| (items, true));
        allow.extend(
            items
                .split(',')
                .map(|item| item.trim().trim_matches('"'))
                .filter(|item| !item.is_empty())
                .map(str::to_owned),
        );
        if closed {
            break;
        }
    }
    if allow.is_empty() {
        return Err("deny.toml: `[licenses]` has no `allow` list".to_owned());
    }
    Ok(allow)
}

/// One line of `npm-licenses.txt`: packages named `pattern` (a trailing `*`
/// matches any rest) may use `licence`, for `reason`.
#[derive(Debug, PartialEq, Eq)]
pub struct Exception {
    pub pattern: String,
    pub licence: String,
    pub reason: String,
}

impl Exception {
    fn matches(&self, name: &str) -> bool {
        self.pattern
            .strip_suffix('*')
            .map_or(self.pattern == name, |prefix| name.starts_with(prefix))
    }
}

/// Reads `npm-licenses.txt`: `<package> <licence> # <reason>` per line,
/// `#` lines are comments.
///
/// # Errors
///
/// One finding per line without package, licence or reason.
pub fn exceptions(text: &str) -> Result<Vec<Exception>, Vec<String>> {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (entry, reason) = line.split_once('#').unwrap_or((line, ""));
        let fields: Vec<&str> = entry.split_whitespace().collect();
        let reason = reason.trim();
        match fields.as_slice() {
            [pattern, licence] if !reason.is_empty() => found.push(Exception {
                pattern: (*pattern).to_owned(),
                licence: (*licence).to_owned(),
                reason: reason.to_owned(),
            }),
            _ => problems.push(format!(
                "npm-licenses.txt:{}: expected `<package> <licence> # <reason>`",
                number + 1
            )),
        }
    }
    if problems.is_empty() { Ok(found) } else { Err(problems) }
}

/// Whether the SPDX expression can be met with the `allowed` licences:
/// `OR` needs one side, `AND` both, `A WITH B` counts as one licence.
/// Anything it cannot read counts as not allowed.
#[must_use]
pub fn satisfied(expression: &str, allowed: &[&str]) -> bool {
    let spaced = expression.replace('(', " ( ").replace(')', " ) ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    let mut position = 0;
    let result = or_expression(&tokens, &mut position, allowed);
    result == Some(true) && position == tokens.len()
}

fn or_expression(tokens: &[&str], position: &mut usize, allowed: &[&str]) -> Option<bool> {
    let mut value = and_expression(tokens, position, allowed)?;
    while tokens.get(*position) == Some(&"OR") {
        *position += 1;
        value |= and_expression(tokens, position, allowed)?;
    }
    Some(value)
}

fn and_expression(tokens: &[&str], position: &mut usize, allowed: &[&str]) -> Option<bool> {
    let mut value = term(tokens, position, allowed)?;
    while tokens.get(*position) == Some(&"AND") {
        *position += 1;
        value &= term(tokens, position, allowed)?;
    }
    Some(value)
}

fn term(tokens: &[&str], position: &mut usize, allowed: &[&str]) -> Option<bool> {
    let token = *tokens.get(*position)?;
    *position += 1;
    if token == "(" {
        let value = or_expression(tokens, position, allowed)?;
        if tokens.get(*position) != Some(&")") {
            return None;
        }
        *position += 1;
        return Some(value);
    }
    if matches!(token, ")" | "AND" | "OR" | "WITH") {
        return None;
    }
    let licence = if tokens.get(*position) == Some(&"WITH") {
        let exception = tokens.get(*position + 1)?;
        *position += 2;
        format!("{token} WITH {exception}")
    } else {
        token.to_owned()
    };
    Some(allowed.contains(&licence.as_str()))
}

/// Findings for the production packages of a `package-lock.json`
/// (lockfile version 2 or 3): every package that is not `dev` needs a
/// licence the allow list or one of its exceptions meets. An exception no
/// package uses is a finding too, so the list stays true.
#[must_use]
pub fn check(lock: &Value, allow: &[String], exceptions: &[Exception]) -> Vec<String> {
    let Some(packages) = lock.get("packages").and_then(Value::as_object) else {
        return vec!["package-lock.json has no `packages` (lockfile version 2 or later needed)".to_owned()];
    };
    let mut problems = Vec::new();
    let mut used = vec![false; exceptions.len()];
    let mut paths: Vec<_> = packages.iter().collect();
    paths.sort_by_key(|(path, _)| path.as_str());
    for (path, package) in paths {
        let is = |key: &str| package.get(key).and_then(Value::as_bool) == Some(true);
        if path.is_empty() || is("dev") || is("link") {
            continue;
        }
        let name = package.get("name").and_then(Value::as_str).unwrap_or_else(|| {
            path.rsplit_once("node_modules/")
                .map_or(path.as_str(), |(_, name)| name)
        });
        let Some(licence) = package.get("license").and_then(Value::as_str) else {
            problems.push(format!("{path}: no licence in package-lock.json"));
            continue;
        };
        let mut allowed: Vec<&str> = allow.iter().map(String::as_str).collect();
        if satisfied(licence, &allowed) {
            continue;
        }
        for (index, exception) in exceptions.iter().enumerate() {
            if exception.matches(name) {
                allowed.push(&exception.licence);
                used[index] = true;
            }
        }
        if !satisfied(licence, &allowed) {
            problems.push(format!(
                "{path}: licence `{licence}` is not in the `allow` list of deny.toml; replace the package or add an exception with its reason to npm-licenses.txt"
            ));
        }
    }
    for (exception, used) in exceptions.iter().zip(used) {
        if !used {
            problems.push(format!(
                "npm-licenses.txt: exception `{} {}` is used by no production package; remove it",
                exception.pattern, exception.licence
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DENY: &str = r#"
[advisories]
allow = ["not-this"]

[licenses]
# comment
allow = [
    "MIT", # inline
    "Apache-2.0 WITH LLVM-exception",
]
confidence-threshold = 0.93

[bans]
"#;

    #[test]
    fn reads_the_allow_list_of_the_licenses_table_only() {
        assert_eq!(allow_list(DENY).unwrap(), vec!["MIT", "Apache-2.0 WITH LLVM-exception"]);
        assert_eq!(
            allow_list("[licenses]\nallow = [\"ISC\", \"MIT\"]\n").unwrap(),
            vec!["ISC", "MIT"]
        );
        assert!(allow_list("[advisories]\nallow = [\"MIT\"]\n").is_err());
        assert!(allow_list("[licenses]\nallow = []\n").is_err());
        assert!(allow_list("[licenses]\nallowed = [\"MIT\"]\n").is_err());
    }

    #[test]
    fn reads_exceptions_and_requires_a_reason() {
        let text = "# head\n\nlightningcss* MPL-2.0 # build tool only\n";
        let found = exceptions(text).unwrap();
        assert_eq!(
            found,
            vec![Exception {
                pattern: "lightningcss*".to_owned(),
                licence: "MPL-2.0".to_owned(),
                reason: "build tool only".to_owned(),
            }]
        );
        assert!(found[0].matches("lightningcss-linux-x64-gnu"));
        assert!(!found[0].matches("other"));
        let exact = Exception {
            pattern: "a".to_owned(),
            licence: "X".to_owned(),
            reason: "r".to_owned(),
        };
        assert!(exact.matches("a"));
        assert!(!exact.matches("ab"));
        assert_eq!(
            exceptions("a MPL-2.0\nb # reason\nc MPL-2.0 #   \n").unwrap_err(),
            vec![
                "npm-licenses.txt:1: expected `<package> <licence> # <reason>`",
                "npm-licenses.txt:2: expected `<package> <licence> # <reason>`",
                "npm-licenses.txt:3: expected `<package> <licence> # <reason>`",
            ]
        );
    }

    const ALLOWED: [&str; 3] = ["MIT", "ISC", "Apache-2.0 WITH LLVM-exception"];

    #[test]
    fn meets_expressions_with_allowed_licences() {
        let met = [
            "MIT",
            "GPL-3.0 OR MIT",
            "MIT OR GPL-3.0",
            "(MIT AND ISC)",
            "(GPL-3.0 OR MIT) AND ISC",
            "GPL-3.0 AND ISC OR MIT",
            "Apache-2.0 WITH LLVM-exception",
        ];
        let missed: Vec<&str> = met
            .into_iter()
            .filter(|expression| !satisfied(expression, &ALLOWED))
            .collect();
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn rejects_other_and_unreadable_expressions() {
        let rejected = [
            "GPL-3.0",
            "MIT AND GPL-3.0",
            "GPL-3.0 AND MIT",
            "MIT WITH LLVM-exception",
            "",
            "(MIT",
            "MIT)",
            "MIT OR",
            "AND MIT",
            "MIT WITH",
            "MIT ISC",
            "()",
        ];
        let passed: Vec<&str> = rejected
            .into_iter()
            .filter(|expression| satisfied(expression, &ALLOWED))
            .collect();
        assert!(passed.is_empty(), "{passed:?}");
    }

    fn allow() -> Vec<String> {
        vec!["MIT".to_owned()]
    }

    #[test]
    fn production_packages_need_an_allowed_licence() {
        let lock = json!({"packages": {
            "": {"name": "app"},
            "node_modules/a": {"license": "MIT"},
            "node_modules/dev-only": {"license": "GPL-3.0", "dev": true},
            "node_modules/linked": {"link": true},
            "node_modules/b": {"license": "GPL-3.0", "optional": true},
            "node_modules/x/node_modules/c": {},
        }});
        assert_eq!(
            check(&lock, &allow(), &[]),
            vec![
                "node_modules/b: licence `GPL-3.0` is not in the `allow` list of deny.toml; replace the package or add an exception with its reason to npm-licenses.txt",
                "node_modules/x/node_modules/c: no licence in package-lock.json",
            ]
        );
        assert_eq!(check(&json!({}), &allow(), &[]).len(), 1);
    }

    #[test]
    fn exceptions_apply_to_their_packages_and_must_be_used() {
        let lock = json!({"packages": {
            "node_modules/css": {"license": "MPL-2.0"},
            "node_modules/v/node_modules/css-linux": {"license": "MPL-2.0"},
            "node_modules/alias": {"name": "real", "license": "MPL-2.0"},
            "node_modules/other": {"license": "MPL-2.0"},
        }});
        let exception = |pattern: &str| Exception {
            pattern: pattern.to_owned(),
            licence: "MPL-2.0".to_owned(),
            reason: "r".to_owned(),
        };
        let problems = check(
            &lock,
            &allow(),
            &[exception("css*"), exception("real"), exception("unused")],
        );
        assert_eq!(
            problems,
            vec![
                "node_modules/other: licence `MPL-2.0` is not in the `allow` list of deny.toml; replace the package or add an exception with its reason to npm-licenses.txt",
                "npm-licenses.txt: exception `unused MPL-2.0` is used by no production package; remove it",
            ]
        );
    }
}
