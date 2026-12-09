//! Changelog view with reasons (#175, `okf/architecture/changelog.md`):
//! what changed in each version and why. Core, no switch. The text is
//! embedded at build time (`build.rs`): `CHANGELOG.md`, `VERSION` and,
//! outside a release, the fragments of `changes/`.

mod commands;
pub mod parse;
mod views;

pub use parse::{Changelog, Entry, Group, Version};

mod sources {
    include!(concat!(env!("OUT_DIR"), "/changelog_sources.rs"));
}

/// The changelog of this build, newest version first; parsed once.
#[must_use]
pub fn current() -> &'static Changelog {
    static CHANGELOG: std::sync::OnceLock<Changelog> = std::sync::OnceLock::new();
    CHANGELOG.get_or_init(|| parse::changelog(sources::CHANGELOG.unwrap_or(""), sources::VERSION, sources::FRAGMENTS))
}

/// The key of the newest version, for the dot on the navigation entry
/// (CHG-05); `None` when there is nothing to show.
#[must_use]
pub fn newest() -> Option<&'static str> {
    current().versions.first().map(|version| version.id.as_str())
}
