//! Guided tests, demonstrations and experiments for your BST.
//!
//!     cargo run --bin test_runner              guided run with Enter between stages
//!     cargo run --bin test_runner -- --no-pause   run every stage without stopping
//!
//! You don't need to edit this file.

use std::panic::{catch_unwind, AssertUnwindSafe};

use binary_search_tree::checks::experiments::{self, Data};
use binary_search_tree::checks::isolate::{run_group, Tally};
use binary_search_tree::checks::ui::{self, paint, Color};
use binary_search_tree::checks::{self, cases};

fn main() {
    if checks::run_child_mode() {
        return;
    }
    let args: Vec<String> = std::env::args().collect();
    ui::configure(&args);
    checks::with_big_stack(run);
}

fn summary(results: &[(&str, Tally)]) -> bool {
    println!("{}", paint("\nCorrectness summary", Color::Cyan));
    for (name, t) in results {
        let mut line = format!("  {name:<15} {}/{} passed", t.passed, t.total);
        if !t.ok() {
            line += &format!("; {} failed; {} errors", t.failed, t.errors);
        }
        println!(
            "{}",
            paint(&line, if t.ok() { Color::Green } else { Color::Red })
        );
    }
    let total: usize = results.iter().map(|(_, t)| t.total).sum();
    let passed: usize = results.iter().map(|(_, t)| t.passed).sum();
    let color = if passed == total {
        Color::Green
    } else {
        Color::Red
    };
    println!(
        "{}",
        paint(&format!("  Overall: {passed}/{total} passed"), color)
    );
    passed == total
}

fn run() {
    println!("BST: Word Frequency Analyzer — Guided Tests (Rust)");
    if cfg!(feature = "solution") {
        println!("INSTRUCTOR MODE: testing instructor/bst_solution.rs instead of src/bst.rs");
    }
    ui::warn_changed_files();
    ui::header("1", "Isolated method correctness");
    println!("Every method group runs even if an earlier group fails.");
    println!("Read any group that needs work before continuing. Public methods and their helpers are one task.");
    let mut results = Vec::new();
    for (index, name) in cases::CORE_GROUPS.iter().enumerate() {
        // Pause only after a group that needs work: a passing group is one line.
        let previous_ok = results.last().map_or(true, |(_, t): &(&str, Tally)| t.ok());
        if index > 0 && !previous_ok && !ui::pause(&format!("{name} correctness tests")) {
            summary(&results);
            println!("Stopped early. Correctness is incomplete; later phases have not run.");
            return;
        }
        let title = if *name == "frequency" {
            "FREQUENCY (top_n)".to_string()
        } else {
            name.to_uppercase()
        };
        results.push((*name, run_group(&title, name)));
    }
    if !summary(&results) {
        println!(
            "{}",
            paint(
                "\nFix the failed tests/errors and rerun. Integration, demonstrations,",
                Color::Yellow
            )
        );
        println!(
            "{}",
            paint(
                "and experiments are skipped until all core correctness groups pass.",
                Color::Yellow
            )
        );
        return;
    }
    println!("{}", paint("All core unit tests passed.", Color::Green));

    if !ui::pause("integration correctness") {
        return;
    }
    ui::header("2", "Integration correctness");
    if !run_group("Real methods working together", "integration").ok() {
        println!(
            "{}",
            paint(
                "Integration did not pass. Fix the issues and rerun before the demonstrations.",
                Color::Yellow
            )
        );
        return;
    }

    let mut data = Data::default();
    let phases: [(&str, &str); 4] = [
        ("3", "Watch your tree grow"),
        ("4", "Sorted vs shuffled"),
        ("5", "Real texts"),
        ("6", "Interactive explorer"),
    ];
    for (number, title) in phases {
        if !ui::pause(&title.to_lowercase()) {
            return;
        }
        ui::header(number, title);
        let outcome = catch_unwind(AssertUnwindSafe(|| match number {
            "3" => experiments::grow_demo(),
            "4" => experiments::shape_experiment(&mut data),
            "5" => {
                if run_group(
                    "Real texts: your counts match an independent count",
                    "texts",
                )
                .ok()
                {
                    experiments::text_report(&mut data);
                } else {
                    println!("Fix the text results above; the word charts appear once they match.");
                }
            }
            _ => {
                println!(
                    "The explorer is a web page. It starts with the trees YOUR code built from the"
                );
                println!("texts, then lets you build trees yourself to see why some branches got so deep.");
                experiments::collect_all(&mut data);
                if ui::interactive() {
                    experiments::open_explorer(&data, None);
                } else if experiments::write_explorer_data(&data, None).is_ok() {
                    println!("Data written to explorer/your_trees.js (browser not opened in --no-pause mode).");
                }
            }
        }));
        if outcome.is_err() {
            println!("This phase stopped because of the error above. Review it before running the remaining phases.");
            return;
        }
    }
    println!("\nRequired walkthrough finished. Bonus methods do not affect the core score.");
    if ui::ask_yes_no("\nRun optional bonus correctness tests? (y/n): ") {
        ui::header("Bonus", "Optional traversals");
        run_group("BONUS", "bonus");
    }
    println!("\nSession complete. Review the summaries above for any reported issues.");
}
