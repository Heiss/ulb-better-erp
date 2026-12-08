//! `cargo xtask check-changes`: form of the changelog fragments in `changes/`.

pub const USAGE: &str = "";

pub fn run(_args: &[String]) -> Result<(), Vec<String>> {
    crate::check_dir("changes", |_, text| crate::changes::check_fragment(text))
}
