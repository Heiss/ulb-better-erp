//! `cargo xtask npm-licenses`: the npm production dependencies meet the
//! licence `allow` list of `deny.toml` or an exception with its reason in
//! `npm-licenses.txt` (#183, `okf/ops/ci.md`).

use crate::{licenses, read_file};

pub const USAGE: &str = "[package-lock.json] [deny.toml] [npm-licenses.txt]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = |index: usize, default: &'static str| args.get(index).map_or(default, String::as_str);
    let lock_path = path(0, "package-lock.json");
    let lock: serde_json::Value =
        serde_json::from_str(&read_file(lock_path)?).map_err(|error| vec![format!("{lock_path}: {error}")])?;
    let allow = licenses::allow_list(&read_file(path(1, "deny.toml"))?).map_err(|error| vec![error])?;
    let exceptions = licenses::exceptions(&read_file(path(2, "npm-licenses.txt"))?)?;
    let problems = licenses::check(&lock, &allow, &exceptions);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("xtask-npm-licenses-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn checks_the_lock_file_against_allow_list_and_exceptions() {
        let lock = write("lock", r#"{"packages": {"node_modules/a": {"license": "MIT"}, "node_modules/b": {"license": "MPL-2.0"}}}"#);
        let deny = write("deny", "[licenses]\nallow = [\"MIT\"]\n");
        let ok = write("ok", "b MPL-2.0 # reason\n");
        assert_eq!(run(&[lock.clone(), deny.clone(), ok]), Ok(()));
        let none = write("none", "");
        assert_eq!(run(&[lock.clone(), deny.clone(), none.clone()]).unwrap_err().len(), 1);
        let bad = write("bad", "b MPL-2.0\n");
        assert_eq!(run(&[lock.clone(), deny, bad]).unwrap_err().len(), 1);
        let no_allow = write("no-allow", "[bans]\n");
        assert_eq!(run(&[lock, no_allow, none.clone()]).unwrap_err().len(), 1);
        let broken = write("broken", "not json");
        assert!(run(std::slice::from_ref(&broken)).unwrap_err()[0].starts_with(&broken));
    }

    #[test]
    fn the_repository_meets_its_policy() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let args = ["package-lock.json", "deny.toml", "npm-licenses.txt"].map(|file| format!("{root}/{file}"));
        assert_eq!(run(&args), Ok(()));
    }
}
