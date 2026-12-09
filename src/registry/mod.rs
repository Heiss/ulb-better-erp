//! The registry (#13, S9, GRD-14, INT-01, INT-02): bundles, their commands
//! and views register themselves with `inventory::submit!` in their own
//! files; no shared list names them (`okf/architecture/registry.md`,
//! pattern `okf/architecture/patterns/runtime-self-registration.md`).
//!
//! * A [`Command`] is the one implementation of an action. The registry
//!   mounts it as a REST route under its path and lists it as an MCP tool
//!   under its name; both doors call [`execute`] with the signed-in caller,
//!   so they cannot differ in rights or checks.
//! * A [`Views`] entry is a bundle's page routes; the registry wraps them in
//!   the bundle's switch.
//! * A [`BundleEntry`] declares a bundle with its dependencies; every bundle
//!   outside the core has an on/off switch per instance and per space.

mod commands;
mod console;
mod mcp;
pub mod reader;
mod rest;
mod switches;

use std::future::Future;
use std::pin::Pin;

use laravel::prelude::*;
use laravel::validation::Validate;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use ulb_core::registry::{self as rules, CommandSpec};

pub use switches::{BundleSwitch, all_switches, set_switch, switches_of};

use crate::models::User;

/// HTTP method of a command's REST route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Reads, no change.
    Get,
    /// Creates or runs an action.
    Post,
    /// Replaces.
    Put,
    /// Changes part of a resource.
    Patch,
    /// Deletes.
    Delete,
}

impl Method {
    /// Upper-case name, as HTTP writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }

    /// Whether the input comes from the query string instead of a body.
    #[must_use]
    pub const fn reads_query(self) -> bool {
        matches!(self, Self::Get | Self::Delete)
    }
}

/// What a command's implementation returns.
pub type CommandFuture = Pin<Box<dyn Future<Output = laravel::Result<Value>> + Send>>;

/// One action of a bundle or of the core, reachable through REST and MCP.
#[derive(Debug)]
pub struct Command {
    /// Bundle key, or `"core"` for parts of the core.
    pub bundle: &'static str,
    /// Unique name and MCP tool name, such as `org.units.store`.
    pub name: &'static str,
    /// REST method.
    pub method: Method,
    /// REST path under `/api/`; `{param}` placeholders are input fields.
    pub path: &'static str,
    /// HTTP status of a successful REST answer (`200`, `201`).
    pub status: u16,
    /// What the command does, for people and models.
    pub description: &'static str,
    /// JSON Schema of the input object.
    pub input_schema: fn() -> Value,
    /// The implementation. It checks the caller's rights itself and fails
    /// with the HTTP status REST answers (`403`, `404`, `422`).
    pub run: fn(Call) -> CommandFuture,
}

inventory::collect!(Command);

/// A bundle's page routes, registered under the bundle's own prefix and
/// switch: when the bundle is off for the instance (or the route's
/// `{space_id}`), every route under the prefix answers `404`.
#[derive(Debug)]
pub struct Views {
    /// Bundle key.
    pub bundle: &'static str,
    /// Path prefix of every view of the bundle, such as `/tickets`.
    pub prefix: &'static str,
    /// Adds the routes (in the `web` group).
    pub routes: fn(&mut Router),
}

inventory::collect!(Views);

/// A feature bundle as the registry knows it.
#[derive(Debug)]
pub struct BundleEntry {
    /// Key, 4 to 32 characters of a-z, 0-9, '-'.
    pub key: &'static str,
    /// Keys of the bundles it needs.
    pub depends_on: &'static [&'static str],
    /// One line for the switch list.
    pub description: &'static str,
}

inventory::collect!(BundleEntry);

impl ulb_core::Bundle for BundleEntry {
    fn key(&self) -> ulb_core::BundleKey {
        self.key
    }

    fn depends_on(&self) -> &[ulb_core::BundleKey] {
        self.depends_on
    }
}

/// One run of a command: who calls, with which input.
#[derive(Debug)]
pub struct Call {
    /// The signed-in caller; every check uses their rights.
    pub user: User,
    /// The input object (REST: body or query plus path parameters; MCP:
    /// the arguments).
    pub input: Map<String, Value>,
}

impl Call {
    /// The input as `T`.
    ///
    /// # Errors
    ///
    /// `422` with serde's message when the input does not fit `T`.
    pub fn input<T: DeserializeOwned>(&self) -> laravel::Result<T> {
        serde_json::from_value(Value::Object(self.input.clone()))
            .map_err(|error| laravel::abort_with(422, format!("invalid input: {error}")))
    }

    /// The input as a `#[laravel::input]` type, checked by its rules first,
    /// so both doors answer a rule failure with Laravel's `422` and field
    /// errors. The type's request-level `authorize` does not run (there is
    /// no HTTP request on the MCP door): rights checks belong in the
    /// command's `run` (test `no_input_relies_on_request_authorization`).
    ///
    /// # Errors
    ///
    /// `422` with the field errors, or when the input does not fit `T`.
    pub async fn valid<T: Validate + DeserializeOwned>(&self) -> laravel::Result<T> {
        T::declared_rules().validate(&self.input).await?;
        self.input()
    }

    /// The id in the input field `name` (a path parameter); `404` when it
    /// is not a number, as route model binding answers.
    ///
    /// # Errors
    ///
    /// `404`.
    pub fn id(&self, name: &str) -> laravel::Result<u64> {
        self.input.get(name).and_then(Value::as_u64).or_abort(404)
    }
}

/// Serializes a command's result.
///
/// # Errors
///
/// `500` when the value cannot be serialized (a programming error).
pub fn to_json(value: impl serde::Serialize) -> laravel::Result<Value> {
    serde_json::to_value(value).map_err(|error| laravel::abort_with(500, error.to_string()))
}

/// Every registered command, sorted by name.
#[must_use]
pub fn commands() -> Vec<&'static Command> {
    let mut all: Vec<&'static Command> = inventory::iter::<Command>.into_iter().collect();
    all.sort_by_key(|command| command.name);
    all
}

/// Every registered bundle, sorted by key.
#[must_use]
pub fn bundles() -> Vec<&'static BundleEntry> {
    let mut all: Vec<&'static BundleEntry> = inventory::iter::<BundleEntry>.into_iter().collect();
    all.sort_by_key(|bundle| bundle.key);
    all
}

/// Every views entry, sorted by prefix.
#[must_use]
pub fn views() -> Vec<&'static Views> {
    let mut all: Vec<&'static Views> = inventory::iter::<Views>.into_iter().collect();
    all.sort_by_key(|views| views.prefix);
    all
}

/// The command called `name`.
#[must_use]
pub fn command(name: &str) -> Option<&'static Command> {
    inventory::iter::<Command>
        .into_iter()
        .find(|command| command.name == name)
}

/// What the core's rules check about a command.
#[must_use]
pub fn spec(command: &Command) -> CommandSpec {
    CommandSpec {
        bundle: command.bundle.to_owned(),
        name: command.name.to_owned(),
        method: command.method.as_str().to_owned(),
        path: command.path.to_owned(),
        input_schema: (command.input_schema)(),
    }
}

/// Checks the declarations: bundle keys and dependencies
/// ([`ulb_core::resolve`]) and commands ([`rules::check`]). Runs when the
/// application boots, so a wrong declaration stops the start.
///
/// # Errors
///
/// Every problem, one per line.
pub fn check() -> Result<(), String> {
    let bundles = bundles();
    let entries: Vec<&dyn ulb_core::Bundle> = bundles.iter().map(|bundle| *bundle as &dyn ulb_core::Bundle).collect();
    let mut problems = Vec::new();
    if let Err(error) = ulb_core::resolve(&entries) {
        problems.push(error.to_string());
    }
    if bundles.iter().any(|bundle| bundle.key == rules::CORE) {
        problems.push(format!("bundle key `{}` is reserved for the core", rules::CORE));
    }
    let keys: Vec<&str> = bundles.iter().map(|bundle| bundle.key).collect();
    let specs: Vec<CommandSpec> = commands().into_iter().map(spec).collect();
    problems.extend(rules::check(&specs, &keys).iter().map(ToString::to_string));
    let views: Vec<(&str, &str)> = views().iter().map(|views| (views.bundle, views.prefix)).collect();
    problems.extend(rules::check_views(&views, &keys).iter().map(ToString::to_string));
    problems.extend(crate::references::problems(&keys));
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// Mounts the MCP endpoint, every command's REST route and every bundle's
/// views; called once from `src/routes/web.rs`. Commands and MCP need a
/// signed-in caller: the session, or in zone N the read-only token of zone
/// V3 ([`reader::api_caller`], #159; other API tokens follow with #89).
pub fn routes(route: &mut Router) {
    route.get("/mcp", mcp::not_allowed);
    route.delete("/mcp", mcp::not_allowed);
    route.middleware(reader::api_caller).group(|route| {
        route.post("/mcp", mcp::endpoint);
        for command in commands() {
            rest::mount(route, command);
        }
    });
    for views in views() {
        route
            .prefix(views.prefix)
            .middleware(switches::require_bundle(views.bundle))
            .group(views.routes);
    }
}

/// Runs a command for `user`: refuses (`403`) a command other than `GET`
/// for a read-only account (#159) and a command whose bundle is switched
/// off for the instance or for the input's space, then calls it. REST and
/// MCP both come here.
///
/// # Errors
///
/// The refusal, or the command's own error.
pub async fn execute(command: &'static Command, user: User, input: Map<String, Value>) -> laravel::Result<Value> {
    if !may_run(&user, command) {
        return Err(read_only(command));
    }
    let on = command.bundle == rules::CORE
        || rules::is_on(
            command.bundle,
            rules::space_of(&input),
            &switches_of(command.bundle).await?,
        );
    if !on {
        return Err(switched_off(command.bundle));
    }
    (command.run)(Call { user, input }).await
}

/// Whether `user` may run `command` at all: a read-only account runs `GET`
/// commands only (`ulb_core::zone::reader::may_run`).
#[must_use]
pub fn may_run(user: &User, command: &Command) -> bool {
    !user.account_kind().read_only() || ulb_core::zone::reader::may_run(command.method.as_str())
}

/// The refusal for a read-only account; tests compare against its text.
pub fn read_only(command: &Command) -> laravel::Error {
    laravel::abort_with(
        403,
        format!("read-only account: `{}` is not a GET command", command.name),
    )
}

/// The refusal for a switched-off bundle; tests compare against its text.
pub fn switched_off(bundle: &str) -> laravel::Error {
    laravel::abort_with(403, format!("bundle `{bundle}` is switched off"))
}
