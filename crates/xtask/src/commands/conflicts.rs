//! `cargo xtask conflicts`: merge conflicts between the open pull requests
//! (`crate::conflicts`, okf/ops/merge-conflicts.md).

pub const USAGE: &str = crate::conflicts::USAGE;

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    crate::conflicts::run(args)
}
