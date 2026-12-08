//! `cargo xtask queue`: the prioritised work queue (`crate::queue`,
//! okf/ops/queue.md).

pub const USAGE: &str = "[options]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    crate::queue::run(args)
}
