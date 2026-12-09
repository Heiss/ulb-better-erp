//! The programs behind [`Host`]: gh, git, cargo-mutants, files, stdout.
//! Straight calls only; every decision is in `steps.rs` and tested there.

use super::steps::Host;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct System;

impl Host for System {
    fn gh(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let output = Command::new("gh").args(args).stderr(Stdio::inherit()).output();
        let output = output.map_err(|error| format!("gh: {error}"))?;
        let failed = format!("gh {}: failed", args.join(" "));
        output.status.success().then_some(output.stdout).ok_or(failed)
    }

    fn checkout(&self, commit: &str) -> bool {
        let git = Command::new("git")
            .args(["checkout", "--quiet", "--detach", commit])
            .status();
        git.is_ok_and(|status| status.success())
    }

    fn mutants(&self, files: &[String], out: &Path) -> Option<i32> {
        let _ = fs::remove_dir_all(out);
        let named = files.iter().flat_map(|file| ["--file", file.as_str()]);
        let base = ["mutants", "--workspace", "--no-shuffle", "--output"];
        let mut cargo = Command::new("cargo");
        cargo.args(base).arg(out).args(named);
        cargo.status().ok()?.code()
    }
}
