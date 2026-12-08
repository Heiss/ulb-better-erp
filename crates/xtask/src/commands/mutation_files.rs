//! `cargo xtask mutation-files`: every Rust file is mutated or excluded on
//! purpose (`crate::mutation_files`).

use crate::{mutation_files, read_file};

pub const USAGE: &str = "<listed.txt> <tracked.txt> [mutants.toml]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask mutation-files {USAGE}")];
    let listed = read_file(args.first().ok_or_else(usage)?)?;
    let tracked = read_file(args.get(1).ok_or_else(usage)?)?;
    let config = read_file(args.get(2).map_or(".cargo/mutants.toml", String::as_str))?;
    mutation_files::check(&listed, &tracked, &config)
}
