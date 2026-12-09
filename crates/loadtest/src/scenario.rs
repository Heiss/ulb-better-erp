//! Scenario files: what a virtual user does after signing in.
//!
//! Every area brings its own file, so no shared list grows
//! (okf/architecture/patterns/runtime-self-registration.md): the core's
//! steps are in `crates/loadtest/scenarios/*.json`, a bundle's in
//! `crates/bundles/<key>/load.json`. The tool merges all of them.
//!
//! ```text
//! {
//!   "area": "core",
//!   "setup": [ { "name": "spaces.index", "path": "/api/spaces", "capture": { "space_id": "/0/id" } } ],
//!   "steps": [ { "name": "home", "weight": 10, "path": "/" } ]
//! }
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::rng::Rng;

/// The variables every step may use: `{vu}` (number of the virtual user,
/// from 1), `{iter}` (its step counter, from 1), `{run}` (the run's id).
pub const BUILT_IN: [&str; 3] = ["vu", "iter", "run"];

/// One scenario file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// `core` or the bundle's key.
    pub area: String,
    /// Why an area has no steps yet (a bundle without HTTP routes).
    #[serde(default)]
    pub reason: Option<String>,
    /// Run once, in order, by every virtual user after signing in.
    #[serde(default)]
    pub setup: Vec<Step>,
    /// Picked at random by weight until the run ends.
    #[serde(default)]
    pub steps: Vec<Step>,
}

/// One request.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Unique over all files; the row of the report.
    pub name: String,
    /// Relative frequency among the steps (ignored in `setup`).
    #[serde(default = "one")]
    pub weight: u32,
    #[serde(default = "get")]
    pub method: String,
    /// Starts with `/`; may hold `{variables}`.
    pub path: String,
    /// JSON body; strings in it may hold `{variables}`.
    #[serde(default)]
    pub body: Option<Value>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Statuses that count as success.
    #[serde(default = "ok")]
    pub expect: Vec<u16>,
    /// Variables taken from the JSON answer: name to JSON pointer.
    #[serde(default)]
    pub capture: BTreeMap<String, String>,
}

fn one() -> u32 {
    1
}

fn get() -> String {
    "GET".to_owned()
}

fn ok() -> Vec<u16> {
    vec![200]
}

const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

impl Step {
    /// Whether the step changes data (sends the XSRF token and a body).
    #[must_use]
    pub fn writes(&self) -> bool {
        self.method != "GET"
    }
}

/// All scenario files of a run, checked.
#[derive(Debug, Clone)]
pub struct Plan {
    pub setup: Vec<Step>,
    pub steps: Vec<Step>,
    /// Running sums of the weights, for picking.
    cumulative: Vec<u64>,
    /// The areas with their file, sorted.
    pub areas: Vec<(String, PathBuf)>,
}

impl Plan {
    /// Merges `scenarios` and checks them; every problem is listed.
    ///
    /// # Errors
    ///
    /// The problems, one per line.
    pub fn new(scenarios: Vec<(PathBuf, Scenario)>) -> Result<Self, String> {
        let mut problems = String::new();
        let mut names = BTreeSet::new();
        let mut areas = BTreeMap::new();
        let (mut setup, mut steps) = (Vec::new(), Vec::new());
        for (file, scenario) in scenarios {
            let place = file.display().to_string();
            if let Some(earlier) = areas.insert(scenario.area.clone(), file.clone()) {
                let _ = writeln!(
                    problems,
                    "{place}: area `{}` also in {}",
                    scenario.area,
                    earlier.display()
                );
            }
            if scenario.setup.is_empty() && scenario.steps.is_empty() && scenario.reason.is_none() {
                let _ = writeln!(problems, "{place}: no steps; give a `reason` why");
            }
            for step in scenario.setup.iter().chain(&scenario.steps) {
                if !names.insert(step.name.clone()) {
                    let _ = writeln!(problems, "{place}: step `{}` is named twice", step.name);
                }
                check_step(&place, step, &mut problems);
            }
            setup.extend(scenario.setup);
            steps.extend(scenario.steps);
        }
        check_variables(&setup, &steps, &mut problems);
        if steps.is_empty() {
            problems.push_str("no steps to run\n");
        }
        if !problems.is_empty() {
            return Err(problems.trim_end().to_owned());
        }
        let cumulative = steps
            .iter()
            .scan(0_u64, |sum, step| {
                *sum += u64::from(step.weight);
                Some(*sum)
            })
            .collect();
        Ok(Self {
            setup,
            steps,
            cumulative,
            areas: areas.into_iter().collect(),
        })
    }

    /// A step by weight.
    pub fn pick(&self, rng: &mut Rng) -> &Step {
        let total = self.cumulative.last().copied().unwrap_or(1);
        let roll = rng.below(total);
        let index = self.cumulative.partition_point(|&sum| sum <= roll);
        &self.steps[index]
    }
}

/// Every `{variable}` is built in or captured by some step.
fn check_variables(setup: &[Step], steps: &[Step], problems: &mut String) {
    let mut known: BTreeSet<String> = BUILT_IN.iter().map(|&name| name.to_owned()).collect();
    for step in setup.iter().chain(steps) {
        known.extend(step.capture.keys().cloned());
    }
    for step in setup.iter().chain(steps) {
        for variable in variables_of(step) {
            if !known.contains(&variable) {
                let _ = writeln!(problems, "step `{}`: no step captures `{{{variable}}}`", step.name);
            }
        }
    }
}

fn check_step(place: &str, step: &Step, problems: &mut String) {
    let name = &step.name;
    let good_name = !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b));
    if !good_name {
        let _ = writeln!(
            problems,
            "{place}: step name `{name}`: 1 to 64 of a-z, 0-9, `.`, `_`, `-`"
        );
    }
    if !METHODS.contains(&step.method.as_str()) {
        let _ = writeln!(problems, "{place}: step `{name}`: method `{}`", step.method);
    }
    if !step.path.starts_with('/') || step.path.starts_with("//") {
        let _ = writeln!(problems, "{place}: step `{name}`: the path starts with one `/`");
    }
    if step.weight == 0 {
        let _ = writeln!(problems, "{place}: step `{name}`: weight 0; remove the step instead");
    }
    if step.expect.is_empty() || step.expect.iter().any(|status| !(100..=599).contains(status)) {
        let _ = writeln!(problems, "{place}: step `{name}`: `expect` lists HTTP statuses");
    }
    if step.body.is_some() && !step.writes() {
        let _ = writeln!(problems, "{place}: step `{name}`: a GET has no body");
    }
    for (variable, pointer) in &step.capture {
        if BUILT_IN.contains(&variable.as_str()) || !(pointer.is_empty() || pointer.starts_with('/')) {
            let _ = writeln!(
                problems,
                "{place}: step `{name}`: capture `{variable}` from `{pointer}`"
            );
        }
    }
}

/// The `{variables}` a step uses in its path and body.
#[must_use]
pub fn variables_of(step: &Step) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    collect(&step.path, &mut found);
    if let Some(body) = &step.body {
        walk(body, &mut |text| collect(text, &mut found));
    }
    found
}

fn walk(value: &Value, visit: &mut impl FnMut(&str)) {
    match value {
        Value::String(text) => visit(text),
        Value::Array(items) => items.iter().for_each(|item| walk(item, visit)),
        Value::Object(map) => map.values().for_each(|item| walk(item, visit)),
        _ => {}
    }
}

fn collect(text: &str, found: &mut BTreeSet<String>) {
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}') else { break };
        found.insert(rest[start + 1..start + end].to_owned());
        rest = &rest[start + end + 1..];
    }
}

/// `text` with every `{variable}` replaced.
///
/// # Errors
///
/// The first variable that has no value yet.
pub fn fill(text: &str, vars: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}') else { break };
        let name = &rest[start + 1..start + end];
        let value = vars.get(name).ok_or_else(|| name.to_owned())?;
        out.push_str(&rest[..start]);
        out.push_str(value);
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `value` with `fill` applied to every string in it.
///
/// # Errors
///
/// The first variable that has no value yet.
pub fn fill_json(value: &Value, vars: &BTreeMap<String, String>) -> Result<Value, String> {
    Ok(match value {
        Value::String(text) => Value::String(fill(text, vars)?),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| fill_json(item, vars))
                .collect::<Result<_, _>>()?,
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| Ok((key.clone(), fill_json(item, vars)?)))
                .collect::<Result<_, String>>()?,
        ),
        other => other.clone(),
    })
}

/// The captured value as text: a string as it is, a number or boolean
/// printed; `None` for anything else or a pointer that finds nothing.
///
/// The pointer is a JSON pointer (RFC 6901) whose segments may also be a
/// selector `[key=value]`: the first object of an array whose field `key`
/// is `value` (compared as text), such as `/[name=Lasttest]/id`.
#[must_use]
pub fn capture(answer: &Value, pointer: &str) -> Option<String> {
    let mut current = answer;
    for segment in pointer.split('/').skip(1) {
        current = match segment.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
            Some(selector) => {
                let (key, value) = selector.split_once('=')?;
                current
                    .as_array()?
                    .iter()
                    .find(|item| text(&item[key]).as_deref() == Some(value))?
            }
            None => current.pointer(&format!("/{segment}"))?,
        };
    }
    text(current)
}

fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// The scenario files of a checkout: `<root>/crates/loadtest/scenarios/*.json`
/// and `<root>/crates/bundles/*/load.json`, sorted by path.
///
/// # Errors
///
/// A file that cannot be read or parsed.
pub fn load(root: &Path) -> Result<Vec<(PathBuf, Scenario)>, String> {
    let mut files = Vec::new();
    files.extend(json_files(&root.join("crates/loadtest/scenarios"))?);
    for bundle in directories(&root.join("crates/bundles"))? {
        let file = bundle.join("load.json");
        if file.is_file() {
            files.push(file);
        }
    }
    files.sort();
    files
        .into_iter()
        .map(|file| {
            let text = std::fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
            let scenario = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", file.display()))?;
            Ok((file, scenario))
        })
        .collect()
}

/// The bundle crates (`crates/bundles/<key>/Cargo.toml`) under `root`.
///
/// # Errors
///
/// The directory cannot be read.
pub fn bundle_crates(root: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(directories(&root.join("crates/bundles"))?
        .into_iter()
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .collect())
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let read = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut paths: Vec<PathBuf> = read.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect();
    paths.sort();
    Ok(paths)
}

fn directories(dir: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(entries(dir)?.into_iter().filter(|path| path.is_dir()).collect())
}

fn json_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(entries(dir)?
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect())
}

#[cfg(test)]
#[path = "scenario_tests.rs"]
mod tests;
