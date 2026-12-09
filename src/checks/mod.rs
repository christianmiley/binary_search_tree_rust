//! Pre-written test runner, experiments and explorer export. No need to edit.

pub mod cases;
pub mod experiments;
pub mod isolate;
pub mod json;
pub mod ui;

/// Folder that holds Cargo.toml, so texts/ and explorer/ are found from any directory.
pub const PROJECT_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// Handle the hidden modes in which a binary re-runs itself as a child process.
/// Returns true if this process was one of those children (and has finished).
pub fn run_child_mode() -> bool {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--child") => {
            let group = args.get(2).cloned().unwrap_or_default();
            let from = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
            isolate::child_main(&group, from);
            true
        }
        Some("--crash-test") => {
            experiments::crash_test_child();
            true
        }
        _ => false,
    }
}

/// Run `work` on a thread with a large stack, so measuring deep (sorted) trees
/// does not overflow. The crash test deliberately uses a normal-size stack.
pub fn with_big_stack<F: FnOnce() + Send + 'static>(work: F) {
    let handle = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(work)
        .expect("could not start a thread");
    if handle.join().is_err() {
        std::process::exit(1);
    }
}
