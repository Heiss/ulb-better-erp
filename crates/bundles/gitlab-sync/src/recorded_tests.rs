//! Replays recorded GitLab answers (`recorded/<name>.json`) as a
//! [`Transport`], so the contract tests run without a live GitLab (#18).
//! The application's tests serve the same files over HTTP.

use std::sync::Mutex;

use serde::Deserialize;
use serde_json::Value;

use crate::api::{Request, Response, Transport};

#[derive(Debug, Deserialize)]
struct Cassette {
    interactions: Vec<Interaction>,
}

#[derive(Debug, Deserialize)]
struct Interaction {
    target: String,
    status: u16,
    #[serde(default)]
    next_page: Option<String>,
    #[serde(default)]
    body: Value,
}

/// Recorded answers by request target, and the targets asked so far.
#[derive(Debug)]
pub struct Recorded {
    answers: Vec<(String, Response)>,
    seen: Mutex<Vec<String>>,
}

impl Recorded {
    pub fn new(answers: Vec<(impl Into<String>, Response)>) -> Self {
        Self {
            answers: answers
                .into_iter()
                .map(|(target, response)| (target.into(), response))
                .collect(),
            seen: Mutex::new(Vec::new()),
        }
    }

    /// The cassette `recorded/<name>.json` of this crate.
    pub fn load(name: &str) -> Self {
        let path = format!("{}/recorded/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let cassette: Cassette = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"));
        Self::new(
            cassette
                .interactions
                .into_iter()
                .map(|interaction| {
                    let response = Response {
                        status: interaction.status,
                        next_page: Response::next_page_of(interaction.next_page.as_deref()),
                        body: interaction.body,
                    };
                    (interaction.target, response)
                })
                .collect(),
        )
    }

    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().map(|seen| seen.clone()).unwrap_or_default()
    }
}

impl Transport for Recorded {
    fn get(&self, request: &Request) -> impl std::future::Future<Output = Result<Response, String>> + Send {
        let target = request.target();
        if let Ok(mut seen) = self.seen.lock() {
            seen.push(target.clone());
        }
        let answer = self
            .answers
            .iter()
            .find(|(recorded, _)| *recorded == target)
            .map(|(_, response)| response.clone())
            .ok_or_else(|| format!("no recorded answer for {target}"));
        std::future::ready(answer)
    }
}

/// Runs a future to its end on a fresh single-thread runtime.
pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(future)
}
