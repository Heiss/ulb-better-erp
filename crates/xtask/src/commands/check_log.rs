//! `cargo xtask check-log`: form of the update log entries in `okf/log/`.

pub const USAGE: &str = "";

pub fn run(_args: &[String]) -> Result<(), Vec<String>> {
    crate::check_dir("okf/log", crate::log::check_entry)
}
