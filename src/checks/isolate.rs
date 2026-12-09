//! Runs test cases so that one broken method can't stop the others.
//!
//! - A `todo!()` or other panic is caught and reported as an ERROR for that case.
//! - A stack overflow (endless recursion) or an endless loop would end or freeze
//!   the whole program, so each group runs in a child copy of this program.
//!   If the child crashes or takes too long, that case is reported and a new
//!   child continues from the next case.

use std::io::{BufRead, BufReader, Read, Write};
use std::panic;
use std::process::{Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

use super::cases;
use super::ui::{paint, Color};

const MARK: &str = "\u{1e}CASE";
const NEWLINE: char = '\u{1f}';
const CASE_SECONDS: u64 = 4;

static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);

// ── Child side ───────────────────────────────────────────────────────────────

pub fn child_main(group: &str, from: usize) {
    panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".to_string());
        let message = if message == "not yet implemented" {
            "not implemented yet (todo!() is still there)".to_string()
        } else {
            message
        };
        let place = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!("{message}{place}"));
    }));
    let list = cases::group(group);
    for (index, case) in list.iter().enumerate().skip(from) {
        println!("{MARK}\t{index}\tSTART");
        std::io::stdout().flush().ok();
        let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| (case.check)()));
        let line = match outcome {
            Ok(Ok(())) => format!("{MARK}\t{index}\tPASS\t"),
            Ok(Err(message)) => format!(
                "{MARK}\t{index}\tFAIL\t{}",
                message.replace('\n', &NEWLINE.to_string())
            ),
            Err(_) => {
                let message = LAST_PANIC
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take()
                    .unwrap_or_default();
                format!(
                    "{MARK}\t{index}\tERROR\t{}",
                    message.replace('\n', &NEWLINE.to_string())
                )
            }
        };
        println!("{line}");
        std::io::stdout().flush().ok();
    }
}

// ── Parent side ──────────────────────────────────────────────────────────────

#[derive(Default, Clone, Copy)]
pub struct Tally {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub errors: usize,
}

impl Tally {
    pub fn ok(&self) -> bool {
        self.passed == self.total
    }
}

enum Outcome {
    Pass,
    Fail(String),
    Error(String),
}

enum Event {
    Line(String),
    Closed,
}

/// Run one child from case `from`; return the outcomes it reported and, if it
/// stopped early, why.
fn run_child(group: &str, from: usize) -> (Vec<(usize, Outcome)>, Option<(usize, String)>) {
    let exe = std::env::current_exe().expect("cannot find this program's path");
    let mut child = match Command::new(exe)
        .args(["--child", group, &from.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            return (
                Vec::new(),
                Some((from, format!("could not start the test process: {e}"))),
            )
        }
    };
    let stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(l) => {
                    if tx.send(Event::Line(l)).is_err() {
                        return;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = tx.send(Event::Closed);
    });
    let err_reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });

    let mut outcomes = Vec::new();
    let mut current = from;
    loop {
        match rx.recv_timeout(Duration::from_secs(CASE_SECONDS)) {
            Ok(Event::Line(line)) => {
                let Some(rest) = line.strip_prefix(MARK) else {
                    println!("    (your output) {line}");
                    continue;
                };
                let parts: Vec<&str> = rest.trim_start_matches('\t').splitn(3, '\t').collect();
                let index: usize = parts
                    .first()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(current);
                let message = parts.get(2).unwrap_or(&"").replace(NEWLINE, "\n");
                match parts.get(1).copied() {
                    Some("START") => current = index,
                    Some("PASS") => outcomes.push((index, Outcome::Pass)),
                    Some("FAIL") => outcomes.push((index, Outcome::Fail(message))),
                    Some("ERROR") => outcomes.push((index, Outcome::Error(message))),
                    _ => {}
                }
            }
            Ok(Event::Closed) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                let status = child.wait().ok();
                let stderr_text = err_reader.join().unwrap_or_default();
                let finished = outcomes.last().map(|(i, _)| *i) == Some(current);
                if status.is_some_and(|s| s.success()) || finished {
                    return (outcomes, None);
                }
                let why = if stderr_text.contains("overflowed its stack") {
                    "stack overflow: the recursion never stopped. Check the base case \
                     (None) and that each recursive call moves to a child node."
                        .to_string()
                } else {
                    format!(
                        "the program crashed ({})",
                        status
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "unknown status".into())
                    )
                };
                return (outcomes, Some((current, why)));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                let _ = child.wait();
                return (
                    outcomes,
                    Some((
                        current,
                        format!(
                            "still running after {CASE_SECONDS} seconds: check for a loop or \
                     recursion that never ends"
                        ),
                    )),
                );
            }
        }
    }
}

/// Run every case of a group (crash-safe) and print a summary like:
///   [PASS] INSERT: 12/12 passed
pub fn run_group(title: &str, group: &str) -> Tally {
    let labels: Vec<String> = cases::group(group).into_iter().map(|c| c.label).collect();
    let mut results: Vec<Option<Outcome>> = (0..labels.len()).map(|_| None).collect();
    let mut from = 0;
    while from < labels.len() {
        let (outcomes, stopped) = run_child(group, from);
        for (index, outcome) in outcomes {
            if index < results.len() {
                results[index] = Some(outcome);
            }
        }
        match stopped {
            Some((index, why)) if index < results.len() => {
                results[index] = Some(Outcome::Error(why));
                from = index + 1;
            }
            _ => break,
        }
    }

    let mut tally = Tally {
        total: labels.len(),
        ..Tally::default()
    };
    let mut details: Vec<(Color, String)> = Vec::new();
    let mut messages: Vec<String> = Vec::new();
    for (label, result) in labels.iter().zip(results) {
        match result {
            Some(Outcome::Pass) => tally.passed += 1,
            Some(Outcome::Fail(msg)) => {
                tally.failed += 1;
                messages.push(msg.clone());
                details.push((
                    Color::Red,
                    format!("FAIL: {label}\n    {}", msg.replace('\n', "\n    ")),
                ));
            }
            Some(Outcome::Error(msg)) => {
                tally.errors += 1;
                messages.push(msg.clone());
                details.push((Color::Yellow, format!("ERROR: {label}\n    {msg}")));
            }
            None => {
                tally.errors += 1;
                messages.push("did not run".into());
                details.push((Color::Yellow, format!("ERROR: {label}\n    did not run")));
            }
        }
    }
    let ok = tally.ok();
    let mut score = format!("{title}: {}/{} passed", tally.passed, tally.total);
    if !ok {
        score += &format!("; {} failed; {} errors", tally.failed, tally.errors);
    }
    let status = if ok { "PASS" } else { "NEEDS WORK" };
    println!(
        "{}",
        paint(
            &format!("\n[{status}] {score}"),
            if ok { Color::Green } else { Color::Red }
        )
    );
    // When every problem has the same message (say, todo!() everywhere), say it once.
    if messages.len() > 1 && tally.failed == 0 && messages.iter().all(|m| *m == messages[0]) {
        let which = if tally.passed == 0 {
            format!("all {}", messages.len())
        } else {
            messages.len().to_string()
        };
        println!(
            "{}",
            paint(
                &format!("  ERROR in {which} cases:\n    {}", messages[0]),
                Color::Yellow
            )
        );
    } else {
        let mut seen_hints = std::collections::HashSet::new();
        for (color, text) in details {
            let text = drop_repeated_hints(&text, &mut seen_hints);
            println!("{}", paint(&format!("  {text}"), color));
        }
    }
    tally
}

/// Remove hint lines (and their more-indented continuation lines) that this
/// group has already shown, so each hint appears once.
fn drop_repeated_hints(message: &str, seen: &mut std::collections::HashSet<String>) -> String {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let lines: Vec<&str> = message.split('\n').collect();
    let mut kept = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim_start().starts_with("hint:") {
            let start = i;
            while i + 1 < lines.len() && indent(lines[i + 1]) > indent(lines[start]) {
                i += 1;
            }
            let block = lines[start..=i].join("\n");
            if seen.insert(block.clone()) {
                kept.push(block);
            }
        } else {
            kept.push(lines[i].to_string());
        }
        i += 1;
    }
    kept.join("\n")
}
