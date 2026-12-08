//! Registers every file `src/commands/<name>.rs` as a `cargo xtask` command,
//! so a new command is a new file and never an edit of a shared list
//! (okf/architecture/patterns/registration-by-directory.md). Directories in
//! `src/commands/` hold the logic of a command; they are modules with a real
//! `mod` line in `main.rs`, because cargo-mutants does not see modules
//! declared in this generated file.

#![expect(clippy::expect_used, reason = "a build script reports failure by panicking")]

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("set by cargo")).join("src/commands");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut modules: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("src/commands exists")
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_stem()?.to_str()?.to_owned();
            let is_command = path.is_file() && path.extension().is_some_and(|ext| ext == "rs");
            is_command.then(|| (name, path.display().to_string()))
        })
        .collect();
    modules.sort();
    let mut code = String::new();
    for (name, file) in &modules {
        writeln!(code, "#[path = {file:?}]\npub mod {name};").expect("write to String");
    }
    code.push_str("/// Every command, sorted by name.\npub const ALL: &[crate::Command] = &[\n");
    for (name, _) in &modules {
        let command = name.replace('_', "-");
        writeln!(
            code,
            "    crate::Command {{ name: {command:?}, usage: {name}::USAGE, run: {name}::run }},"
        )
        .expect("write to String");
    }
    code.push_str("];\n");
    let out = Path::new(&env::var("OUT_DIR").expect("set by cargo")).join("commands.rs");
    fs::write(out, code).expect("OUT_DIR is writable");
}
