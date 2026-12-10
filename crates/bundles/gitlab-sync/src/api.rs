//! The requests the platform sends to GitLab's REST API v4, and how their
//! answers are read. Only `GET` in #18: the platform reads the structure
//! and the instance; writes come with the work items (#19) through the
//! outbox. The [`Transport`] sends a request; the application's transport
//! speaks HTTP with the token, the tests replay recorded answers.

use std::future::Future;

use serde::de::DeserializeOwned;
use serde_json::Value;

/// Items per page, GitLab's maximum.
pub const PER_PAGE: u32 = 100;

/// Pages read at most for one list: 10,000 items, far more groups or
/// projects than one department has. A longer list is refused rather than
/// read for minutes.
pub const MAX_PAGES: u32 = 100;

/// One `GET` below `/api/v4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Path below `/api/v4`, such as `/metadata`.
    pub path: String,
    /// Query parameters, in this order.
    pub query: Vec<(&'static str, String)>,
}

impl Request {
    /// A request without query parameters.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            query: Vec::new(),
        }
    }

    /// Path and query below the instance's base URL, such as
    /// `/api/v4/groups/7/projects?per_page=100&page=1`. The query values
    /// are numbers and `true`/`false`, so they need no encoding.
    #[must_use]
    pub fn target(&self) -> String {
        let query: Vec<String> = self
            .query
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        if query.is_empty() {
            format!("/api/v4{}", self.path)
        } else {
            format!("/api/v4{}?{}", self.path, query.join("&"))
        }
    }

    /// The full URL below the instance's base URL.
    #[must_use]
    pub fn url(&self, base: &str) -> String {
        format!("{base}{}", self.target())
    }

    /// The same request for page `page` of a list.
    #[must_use]
    pub fn page(&self, page: u32) -> Self {
        let mut query = self.query.clone();
        query.push(("per_page", PER_PAGE.to_string()));
        query.push(("page", page.to_string()));
        Self {
            path: self.path.clone(),
            query,
        }
    }
}

/// The instance's metadata: version and edition (GRD-03 needs Ultimate,
/// an enterprise edition).
#[must_use]
pub fn metadata() -> Request {
    Request::new("/metadata")
}

/// The group with the full path `path`.
#[must_use]
pub fn group(path: &str) -> Request {
    Request::new(format!("/groups/{}", encode_path(path)))
}

/// Every group below the group `id`, at any depth (a list).
#[must_use]
pub fn descendant_groups(id: u64) -> Request {
    Request::new(format!("/groups/{id}/descendant_groups"))
}

/// Every project that is not archived in the group `id` and its subgroups
/// (a list).
#[must_use]
pub fn projects(id: u64) -> Request {
    Request {
        path: format!("/groups/{id}/projects"),
        query: vec![
            ("include_subgroups", "true".to_owned()),
            ("archived", "false".to_owned()),
        ],
    }
}

/// A group path as one URL path segment: GitLab takes `ulb%2Fit` for `ulb/it`.
/// The other characters of a checked path need no encoding.
#[must_use]
pub fn encode_path(path: &str) -> String {
    path.replace('/', "%2F")
}

/// GitLab's answer to one request.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    /// HTTP status.
    pub status: u16,
    /// The header `x-next-page`, when it names a page.
    pub next_page: Option<u32>,
    /// The JSON body; `Null` when it was empty or no JSON.
    pub body: Value,
}

impl Response {
    /// Reads the header `x-next-page`: empty on the last page.
    #[must_use]
    pub fn next_page_of(header: Option<&str>) -> Option<u32> {
        header.and_then(|value| value.trim().parse().ok())
    }
}

/// Why a request did not give what was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// No answer: connection refused, timeout, TLS, a redirect.
    Unreachable(String),
    /// `401` or `403`: the token is wrong, expired or lacks a scope.
    Refused(u16),
    /// `404` for the named path: the group does not exist or the token
    /// does not see it.
    NotFound(String),
    /// Any other status that is no success.
    Status(u16),
    /// A success whose body does not have the expected shape.
    Invalid(String),
    /// A list longer than [`MAX_PAGES`] pages.
    TooLong(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable(problem) => write!(f, "GitLab cannot be reached: {problem}"),
            Self::Refused(status) => write!(f, "GitLab refused the token ({status})"),
            Self::NotFound(path) => write!(f, "GitLab knows no {path}, or the token does not see it"),
            Self::Status(status) => write!(f, "GitLab answered {status}"),
            Self::Invalid(problem) => write!(f, "GitLab answered unexpectedly: {problem}"),
            Self::TooLong(path) => write!(f, "{path} has more than {MAX_PAGES} pages"),
        }
    }
}

/// Sends one request to GitLab.
pub trait Transport: Sync {
    /// `GET` of `request`; `Err` only when no answer came.
    fn get(&self, request: &Request) -> impl Future<Output = Result<Response, String>> + Send;
}

/// The body of a successful answer.
///
/// # Errors
///
/// The [`Failure`] its status means.
pub fn success(request: &Request, response: Response) -> Result<Value, Failure> {
    match response.status {
        200..=299 => Ok(response.body),
        401 | 403 => Err(Failure::Refused(response.status)),
        404 => Err(Failure::NotFound(request.path.clone())),
        status => Err(Failure::Status(status)),
    }
}

/// Reads a body as `T`.
///
/// # Errors
///
/// [`Failure::Invalid`] with serde's message.
pub fn parse<T: DeserializeOwned>(request: &Request, body: Value) -> Result<T, Failure> {
    serde_json::from_value(body).map_err(|error| Failure::Invalid(format!("{}: {error}", request.path)))
}

/// One request, its body read as `T`.
///
/// # Errors
///
/// When no answer came, the status is no success, or the body is no `T`.
pub async fn fetch<T: DeserializeOwned>(transport: &impl Transport, request: &Request) -> Result<T, Failure> {
    let response = transport.get(request).await.map_err(Failure::Unreachable)?;
    parse(request, success(request, response)?)
}

/// Every item of a list, page by page, following `x-next-page`.
///
/// # Errors
///
/// As [`fetch`], and [`Failure::TooLong`] after [`MAX_PAGES`] pages.
pub async fn fetch_all<T: DeserializeOwned>(transport: &impl Transport, request: &Request) -> Result<Vec<T>, Failure> {
    let mut items = Vec::new();
    let mut page = 1;
    loop {
        if page > MAX_PAGES {
            return Err(Failure::TooLong(request.path.clone()));
        }
        let paged = request.page(page);
        let response = transport.get(&paged).await.map_err(Failure::Unreachable)?;
        let next = response.next_page;
        let batch: Vec<T> = parse(&paged, success(&paged, response)?)?;
        items.extend(batch);
        match next {
            Some(next) if next > page => page = next,
            _ => return Ok(items),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorded::{Recorded, block_on};
    use serde_json::json;

    #[test]
    fn requests_are_built_as_gitlab_documents_them() {
        assert_eq!(
            metadata().url("https://git.example.test"),
            "https://git.example.test/api/v4/metadata"
        );
        assert_eq!(metadata().target(), "/api/v4/metadata");
        assert_eq!(group("ulb/it").path, "/groups/ulb%2Fit");
        assert_eq!(descendant_groups(7).path, "/groups/7/descendant_groups");
        let page = projects(7).page(2);
        assert_eq!(page.path, "/groups/7/projects");
        assert_eq!(
            page.query,
            vec![
                ("include_subgroups", "true".to_owned()),
                ("archived", "false".to_owned()),
                ("per_page", "100".to_owned()),
                ("page", "2".to_owned()),
            ]
        );
    }

    #[test]
    fn the_next_page_header_is_read() {
        assert_eq!(Response::next_page_of(Some("2")), Some(2));
        assert_eq!(Response::next_page_of(Some(" 3 ")), Some(3));
        assert_eq!(Response::next_page_of(Some("")), None);
        assert_eq!(Response::next_page_of(None), None);
    }

    fn answer(status: u16) -> Response {
        Response {
            status,
            next_page: None,
            body: json!({ "ok": status }),
        }
    }

    #[test]
    fn statuses_map_to_failures() {
        let request = metadata();
        assert_eq!(success(&request, answer(200)), Ok(json!({ "ok": 200 })));
        assert_eq!(success(&request, answer(204)), Ok(json!({ "ok": 204 })));
        assert_eq!(success(&request, answer(401)), Err(Failure::Refused(401)));
        assert_eq!(success(&request, answer(403)), Err(Failure::Refused(403)));
        assert_eq!(
            success(&request, answer(404)),
            Err(Failure::NotFound("/metadata".to_owned()))
        );
        assert_eq!(success(&request, answer(300)), Err(Failure::Status(300)));
        assert_eq!(success(&request, answer(502)), Err(Failure::Status(502)));
    }

    #[test]
    fn failures_read_as_sentences() {
        let all = [
            (
                Failure::Unreachable("refused".into()),
                "GitLab cannot be reached: refused",
            ),
            (Failure::Refused(401), "GitLab refused the token (401)"),
            (
                Failure::NotFound("/groups/x".into()),
                "GitLab knows no /groups/x, or the token does not see it",
            ),
            (Failure::Status(500), "GitLab answered 500"),
            (Failure::Invalid("x".into()), "GitLab answered unexpectedly: x"),
            (
                Failure::TooLong("/groups/1/projects".into()),
                "/groups/1/projects has more than 100 pages",
            ),
        ];
        for (failure, text) in all {
            assert_eq!(failure.to_string(), text);
        }
    }

    #[test]
    fn a_list_is_read_over_all_pages() {
        let recorded = Recorded::load("healthy");
        let projects: Vec<Value> = block_on(fetch_all(&recorded, &projects(10))).unwrap();
        assert_eq!(projects.len(), 4, "two pages");
        assert_eq!(
            recorded.seen(),
            vec![
                "/api/v4/groups/10/projects?include_subgroups=true&archived=false&per_page=100&page=1",
                "/api/v4/groups/10/projects?include_subgroups=true&archived=false&per_page=100&page=2",
            ]
        );
    }

    #[test]
    fn a_page_that_points_back_ends_the_list() {
        let recorded = Recorded::new(vec![(
            "/api/v4/groups/1/descendant_groups?per_page=100&page=1",
            Response {
                status: 200,
                next_page: Some(1),
                body: json!([]),
            },
        )]);
        let groups: Vec<Value> = block_on(fetch_all(&recorded, &descendant_groups(1))).unwrap();
        assert_eq!(groups, Vec::<Value>::new());
        assert_eq!(recorded.seen().len(), 1);
    }

    #[test]
    fn an_endless_list_is_cut_off() {
        let pages: Vec<(String, Response)> = (1..=MAX_PAGES + 1)
            .map(|page| {
                (
                    format!("/api/v4/groups/1/descendant_groups?per_page=100&page={page}"),
                    Response {
                        status: 200,
                        next_page: Some(page + 1),
                        body: json!([]),
                    },
                )
            })
            .collect();
        let recorded = Recorded::new(pages);
        let result: Result<Vec<Value>, Failure> = block_on(fetch_all(&recorded, &descendant_groups(1)));
        assert_eq!(result, Err(Failure::TooLong("/groups/1/descendant_groups".to_owned())));
        assert_eq!(recorded.seen().len(), MAX_PAGES as usize);
    }

    #[test]
    fn bodies_of_another_shape_and_lost_answers_fail() {
        let recorded = Recorded::new(vec![(
            "/api/v4/groups/1/descendant_groups?per_page=100&page=1",
            Response {
                status: 200,
                next_page: None,
                body: json!({ "not": "a list" }),
            },
        )]);
        let result: Result<Vec<Value>, Failure> = block_on(fetch_all(&recorded, &descendant_groups(1)));
        assert!(matches!(result, Err(Failure::Invalid(problem)) if problem.starts_with("/groups/1/descendant_groups")));
        let result: Result<Vec<Value>, Failure> = block_on(fetch_all(&recorded, &descendant_groups(2)));
        assert!(matches!(result, Err(Failure::Unreachable(_))));
        let result: Result<Value, Failure> = block_on(fetch(&recorded, &metadata()));
        assert!(matches!(result, Err(Failure::Unreachable(_))));
    }
}
