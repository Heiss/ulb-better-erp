use std::collections::BTreeMap;
use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // `NAME_FILE` secrets (Docker secrets); the image has no shell to export them.
    let vars: BTreeMap<String, String> = std::env::vars().collect();
    match ulb_core::env_files::resolve(&vars, |path| std::fs::read_to_string(path)) {
        Ok(resolved) => {
            for (name, value) in resolved {
                // SAFETY: still single-threaded; the runtime starts in `run()` below.
                unsafe { std::env::set_var(name, value) };
            }
        }
        Err(error) => {
            eprintln!("configuration error: {error}");
            return ExitCode::FAILURE;
        }
    }
    app::configure().run()
}
