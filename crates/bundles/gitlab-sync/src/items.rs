//! Work items stored in GitLab (#19, GRD-07, GRD-08, GRD-09, ANF-09). A
//! work item `WI-<n>` of the platform is a GitLab issue in a project of a
//! linked team; GitLab is the store, the platform keeps a read model of
//! title and state and links to GitLab for everything else (description,
//! diffs, merge requests: ANF-09). Writes go to GitLab first, through the
//! outbox; the read model follows from GitLab's answer and from the
//! periodic pull of the issues GitLab changed (`okf/architecture/gitlab-sync.md`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use ulb_core::org::UnitId;

use crate::api::{Failure, Method, Request, Transport, fetch, fetch_all};
use crate::structure::Structure;

/// Longest title, as GitLab allows it.
pub const MAX_TITLE: usize = 255;

/// The state of a work item, as GitLab names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Open.
    Opened,
    /// Done or dropped.
    Closed,
}

impl State {
    /// The stored name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Closed => "closed",
        }
    }

    /// The state of a stored name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "opened" => Some(Self::Opened),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }

    /// GitLab's `state_event` that moves an issue into this state.
    #[must_use]
    pub const fn event(self) -> &'static str {
        match self {
            Self::Opened => "reopen",
            Self::Closed => "close",
        }
    }
}

/// The marker the platform writes into the description of an issue it
/// creates, so a repeated delivery finds the issue instead of creating a
/// second one, and the pull links it to its work item.
#[must_use]
pub fn marker(item: u64) -> String {
    format!("<!-- ulb:WI-{item} -->")
}

/// The work item named by the platform's marker in `description`.
#[must_use]
pub fn marked_item(description: &str) -> Option<u64> {
    let start = description.find("<!-- ulb:WI-")? + "<!-- ulb:WI-".len();
    let rest = &description[start..];
    let end = rest.find(" -->")?;
    let digits = &rest[..end];
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

/// A title as the platform accepts it: trimmed, 1 to [`MAX_TITLE`]
/// characters, no control characters.
///
/// # Errors
///
/// The rule it breaks.
pub fn check_title(title: &str) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err(format!("the title needs 1 to {MAX_TITLE} characters"));
    }
    if title.chars().any(char::is_control) {
        return Err("the title must not hold control characters".to_owned());
    }
    Ok(title.to_owned())
}

/// `POST /projects/:id/issues`: a new issue with the item's marker.
#[must_use]
pub fn create(project: u64, item: u64, title: &str) -> Request {
    Request::write(
        Method::Post,
        format!("/projects/{project}/issues"),
        json!({ "title": title, "description": marker(item) }),
    )
}

/// The issues of `project` whose description holds the item's marker.
#[must_use]
pub fn find_marked(project: u64, item: u64) -> Request {
    Request {
        query: vec![("search", format!("ulb:WI-{item}")), ("in", "description".to_owned())],
        ..Request::new(format!("/projects/{project}/issues"))
    }
}

/// A change the platform asks GitLab for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    /// The new title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The new state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
}

impl Change {
    /// The change with a checked title.
    ///
    /// # Errors
    ///
    /// When it changes nothing or the title breaks [`check_title`].
    pub fn checked(self) -> Result<Self, String> {
        if self.title.is_none() && self.state.is_none() {
            return Err("give a title or a state".to_owned());
        }
        let title = self.title.as_deref().map(check_title).transpose()?;
        Ok(Self { title, ..self })
    }
}

/// `PUT /projects/:id/issues/:iid` with the change.
#[must_use]
pub fn update(project: u64, iid: u64, change: &Change) -> Request {
    let mut body = serde_json::Map::new();
    if let Some(title) = &change.title {
        body.insert("title".to_owned(), json!(title));
    }
    if let Some(state) = change.state {
        body.insert("state_event".to_owned(), json!(state.event()));
    }
    Request::write(
        Method::Put,
        format!("/projects/{project}/issues/{iid}"),
        Value::Object(body),
    )
}

/// The issues below group `group` that changed after `after` (GitLab's
/// time stamp, as stored), oldest change first (a list).
#[must_use]
pub fn changed_since(group: u64, after: Option<&str>) -> Request {
    let mut query = vec![
        ("scope", "all".to_owned()),
        ("state", "all".to_owned()),
        ("order_by", "updated_at".to_owned()),
        ("sort", "asc".to_owned()),
    ];
    if let Some(after) = after {
        query.push(("updated_after", after.to_owned()));
    }
    Request {
        query,
        ..Request::new(format!("/groups/{group}/issues"))
    }
}

/// A GitLab user as an issue names them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Person {
    /// Display name.
    pub name: String,
}

/// A GitLab issue, the fields the platform reads.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Issue {
    /// GitLab's global id.
    pub id: u64,
    /// Number within its project.
    pub iid: u64,
    /// Its project.
    pub project_id: u64,
    /// Title.
    pub title: String,
    /// `opened` or `closed`.
    pub state: State,
    /// Description; only the platform's marker is read from it.
    #[serde(default)]
    pub description: Option<String>,
    /// Link to the issue in GitLab.
    pub web_url: String,
    /// When it was created, as GitLab writes it.
    pub created_at: String,
    /// When it last changed, as GitLab writes it.
    pub updated_at: String,
    /// Who created it.
    #[serde(default)]
    pub author: Option<Person>,
}

impl Issue {
    /// The work item the platform's marker names, if any.
    #[must_use]
    pub fn marked_item(&self) -> Option<u64> {
        self.description.as_deref().and_then(marked_item)
    }

    /// What the read model keeps of it.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            title: self.title.clone(),
            state: self.state,
        }
    }
}

/// The organisation unit that owns the work items of `project`: the unit
/// linked to the team whose group holds it. `None` for a project of no
/// team (directly in the root group) or of a team without a unit. Give
/// `structure` with its links (`Structure::with_links`).
#[must_use]
pub fn owner(structure: &Structure, project: u64) -> Option<UnitId> {
    structure
        .teams
        .iter()
        .find(|team| team.projects.iter().any(|candidate| candidate.id == project))
        .and_then(|team| team.unit_id)
}

/// Creates the issue of work item `item` in `project`, unless an earlier
/// delivery already did: then that issue is returned (the outbox delivers
/// at least once).
///
/// # Errors
///
/// When GitLab cannot be asked or refuses.
pub async fn ensure_created(
    transport: &impl Transport,
    project: u64,
    item: u64,
    title: &str,
) -> Result<Issue, Failure> {
    let found: Vec<Issue> = fetch_all(transport, &find_marked(project, item)).await?;
    if let Some(issue) = found.into_iter().find(|issue| issue.marked_item() == Some(item)) {
        return Ok(issue);
    }
    fetch(transport, &create(project, item, title)).await
}

/// Sends a change of issue `iid` in `project`; GitLab's issue afterwards.
///
/// # Errors
///
/// When GitLab cannot be asked or refuses.
pub async fn apply(transport: &impl Transport, project: u64, iid: u64, change: &Change) -> Result<Issue, Failure> {
    fetch(transport, &update(project, iid, change)).await
}

/// The issues below `group` changed after `after`, oldest change first.
///
/// # Errors
///
/// When GitLab cannot be asked or refuses, or the list is too long.
pub async fn changed(transport: &impl Transport, group: u64, after: Option<&str>) -> Result<Vec<Issue>, Failure> {
    fetch_all(transport, &changed_since(group, after)).await
}

/// Whether a write that failed this way may succeed later (GitLab away,
/// busy, or the token being renewed) rather than never (the project gone,
/// the request refused as invalid).
#[must_use]
pub const fn worth_retrying(failure: &Failure) -> bool {
    match failure {
        Failure::Unreachable(_) | Failure::Refused(_) => true,
        Failure::Status(status) => *status == 429 || *status >= 500,
        Failure::NotFound(_) | Failure::Invalid(_) | Failure::TooLong(_) => false,
    }
}

/// What the platform keeps of a work item and records in its history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Title.
    pub title: String,
    /// State.
    pub state: State,
}

impl Snapshot {
    /// As the event log stores it.
    #[must_use]
    pub fn to_value(&self) -> Value {
        json!({ "title": self.title, "state": self.state.as_str() })
    }
}

/// What a pulled issue means for the read model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pulled {
    /// Unknown to the platform: a new work item, created in GitLab.
    New,
    /// Known, and title or state differ: record the change.
    Changed {
        /// The stored state.
        before: Snapshot,
        /// GitLab's state.
        after: Snapshot,
    },
    /// Known and equal (also a change the platform made itself).
    Same,
}

/// Compares a pulled issue with the stored snapshot of its work item.
#[must_use]
pub fn compare(stored: Option<&Snapshot>, issue: &Issue) -> Pulled {
    let after = issue.snapshot();
    match stored {
        None => Pulled::New,
        Some(before) if *before == after => Pulled::Same,
        Some(before) => Pulled::Changed {
            before: before.clone(),
            after,
        },
    }
}

/// The source's own id of a change seen by the pull: one issue changes
/// once per `updated_at`, so a repeated pull stores the change once.
#[must_use]
pub fn change_id(issue: &Issue) -> String {
    format!("issue/{}/{}", issue.id, issue.updated_at)
}

/// Where the next pull starts: the latest `updated_at` among `issues` and
/// the `current` start, by time, not by text (GitLab may write offsets).
/// A time stamp that cannot be read is ignored.
#[must_use]
pub fn cursor<'a>(issues: &'a [Issue], current: Option<&'a str>) -> Option<&'a str> {
    issues
        .iter()
        .map(|issue| issue.updated_at.as_str())
        .chain(current)
        .filter_map(|stamp| millis(stamp).map(|at| (at, stamp)))
        .max_by_key(|(at, _)| *at)
        .map(|(_, stamp)| stamp)
}

/// Milliseconds since the epoch of a GitLab time stamp such as
/// `2026-12-10T08:15:30.123Z` or `2026-12-10T08:15:30.123+00:00`.
#[must_use]
pub fn millis(stamp: &str) -> Option<i64> {
    let (date, rest) = stamp.split_once('T')?;
    let (year, month, day) = three(date, '-')?;
    let (time, offset_ms) = split_offset(rest)?;
    let (clock, fraction) = time.split_once('.').unwrap_or((time, "0"));
    let (hour, minute, second) = three(clock, ':')?;
    let millis: i64 = format!("{fraction:0<3}").get(..3)?.parse().ok()?;
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && (0..24).contains(&hour)
        && (0..60).contains(&minute)
        && (0..61).contains(&second);
    valid.then(|| {
        let days = days_from_civil(year, month, day);
        ((days * 24 + hour) * 60 + minute) * 60_000 + second * 1000 + millis - offset_ms
    })
}

/// Exactly three numbers separated by `separator`.
fn three(text: &str, separator: char) -> Option<(i64, i64, i64)> {
    let mut parts = text.split(separator).map(str::parse::<i64>);
    let numbers = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some(numbers)
}

/// The time of day and the offset from UTC in milliseconds: `Z` or
/// `+hh:mm` / `-hh:mm`.
fn split_offset(rest: &str) -> Option<(&str, i64)> {
    if let Some(time) = rest.strip_suffix('Z') {
        return Some((time, 0));
    }
    let at = rest.rfind(['+', '-'])?;
    let (time, offset) = rest.split_at(at);
    let sign = if offset.starts_with('-') { -1 } else { 1 };
    let (hours, minutes) = offset[1..].split_once(':')?;
    let minutes = hours.parse::<i64>().ok()? * 60 + minutes.parse::<i64>().ok()?;
    Some((time, sign * minutes * 60_000))
}

/// Days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's
/// algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
