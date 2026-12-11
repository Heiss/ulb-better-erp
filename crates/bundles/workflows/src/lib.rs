//! Bundle `workflows` (#37, first slice #38; WF-01): a workflow engine for
//! documents like Jira's, free of the web framework (`okf/ops/bundles.md`).
//!
//! * A workflow is data: a [`Definition`] of states, transitions and, per
//!   transition, its conditions, validators and post-functions. A change
//!   of a definition is a new version; a document stays on the version it
//!   started with.
//! * A transition is a pure function of the definition, the document's
//!   state and what is known about the actor ([`Facts`]): [`check`] decides
//!   it, [`apply`] computes the document's fields after it. The glue in the
//!   application (`crate::bundles::workflows`) loads the facts, stores the
//!   versions, bindings and documents, and runs the post-functions other
//!   bundles register.

mod definition;
mod engine;

pub use definition::{
    Category, Condition, Definition, DefinitionError, FEEDBACK_PLACEHOLDERS, Known, MAX_COMMENT_CHARS,
    MAX_FEEDBACK_CHARS, MAX_LABEL_CHARS, MAX_STATES, MAX_TRANSITIONS, PostFunction, State, Transition, Validator,
    feedback_text, valid_feedback, valid_key,
};
pub use engine::{Facts, Fields, Refusal, TransitionInput, apply, available, check, feedback};

/// The bundle's key.
pub const KEY: &str = "workflows";

#[cfg(test)]
mod definition_tests;
#[cfg(test)]
mod engine_tests;
