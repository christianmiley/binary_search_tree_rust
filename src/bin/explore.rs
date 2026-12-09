//! Open the interactive BST explorer in your web browser:
//!
//!     cargo run --bin explore
//!
//! Builds trees with YOUR insert(), saves the measurements to
//! explorer/your_trees.js, and opens explorer/bst_explorer.html. The page's
//! first section works even before your code is finished. "Your trees" needs a
//! working insert(), and the texts part also needs most_frequent().
//! You don't need to edit this file.

use std::panic::{self, catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use binary_search_tree::checks::experiments::{self, Data};
use binary_search_tree::checks::{self, ui};

static LAST_PANIC: Mutex<String> = Mutex::new(String::new());

fn main() {
    if checks::run_child_mode() {
        return;
    }
    ui::configure(&std::env::args().collect::<Vec<_>>());
    checks::with_big_stack(run);
}

/// Run one measurement; on a panic, record a short reason instead of stopping.
fn attempt<T>(label: &str, problems: &mut Vec<String>, work: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(value) => Some(value),
        Err(_) => {
            let why = LAST_PANIC.lock().map(|m| m.clone()).unwrap_or_default();
            problems.push(format!("{label}: {why}"));
            None
        }
    }
}

fn run() {
    panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".into());
        let message = if message == "not yet implemented" {
            "not implemented yet".to_string()
        } else {
            message
        };
        let place = info
            .location()
            .map(|l| format!(" ({}:{})", l.file(), l.line()))
            .unwrap_or_default();
        if let Ok(mut slot) = LAST_PANIC.lock() {
            *slot = format!("{message}{place}");
        }
    }));

    println!("Measuring trees built by your code ...");
    let mut data = Data::default();
    let mut problems = Vec::new();
    data.small = attempt("insert", &mut problems, experiments::collect_small);
    if data.small.is_some() {
        data.growth = attempt(
            "growth experiment",
            &mut problems,
            experiments::collect_growth,
        );
        match attempt("texts", &mut problems, experiments::collect_texts) {
            Some(Ok(rows)) => data.texts = Some(rows),
            Some(Err(e)) => problems.push(format!("texts: {e}")),
            None => {}
        }
        if data.growth.is_some() {
            data.crash = Some(experiments::collect_crash());
        }
    }
    let error = if problems.is_empty() {
        None
    } else {
        let text = format!(
            "{}. Run cargo run --bin test_runner to find the problem.",
            problems.join("; ")
        );
        println!("Some measurements could not run: {text}");
        Some(text)
    };
    experiments::open_explorer(&data, error.as_deref());
}
