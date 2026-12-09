//! `cargo xtask mutants-exit <code>`: whether the exit code of a
//! cargo-mutants shard lets it pass (`crate::mutation::shard_exit`). Used as
//! `cargo mutants ... || cargo xtask mutants-exit $?`.

use crate::mutation;

pub const USAGE: &str = "<exit code>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let code = args
        .first()
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| vec![format!("usage: cargo xtask mutants-exit {USAGE}")])?;
    mutation::shard_exit(code).map_err(|problem| vec![problem])
}
