//! Terminal helpers: colors, headers, and Enter-to-continue prompts.

use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};

static COLOR: AtomicBool = AtomicBool::new(true);
static NO_PAUSE: AtomicBool = AtomicBool::new(false);

/// Read --no-pause / --no-color (and the NO_COLOR environment variable).
pub fn configure(args: &[String]) {
    let no_color = args.iter().any(|a| a == "--no-color") || std::env::var_os("NO_COLOR").is_some();
    COLOR.store(!no_color, Ordering::Relaxed);
    NO_PAUSE.store(args.iter().any(|a| a == "--no-pause"), Ordering::Relaxed);
}

/// Files that came with the assignment; the tests rely on them.
const PROVIDED: [&str; 5] = [
    "src/checks",
    "src/bin",
    "src/lib.rs",
    "Cargo.toml",
    "explorer/bst_explorer.html",
];

/// If git is available, point out provided files that have been edited.
pub fn warn_changed_files() {
    let Ok(out) = std::process::Command::new("git")
        .args(["status", "--porcelain", "--"])
        .args(PROVIDED)
        .current_dir(super::PROJECT_DIR)
        .stderr(std::process::Stdio::null())
        .output()
    else {
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let changed: Vec<&str> = text
        .lines()
        .filter(|l| l.len() > 3)
        .map(|l| l[3..].trim())
        .collect();
    if !out.status.success() || changed.is_empty() {
        return;
    }
    println!(
        "{}",
        paint(
            "\nNote: these files came with the assignment and the tests rely on them,",
            Color::Yellow
        )
    );
    println!("{}", paint("but they have been changed:", Color::Yellow));
    for name in &changed {
        println!("{}", paint(&format!("    {name}"), Color::Yellow));
    }
    println!(
        "{}",
        paint(
            &format!(
                "If you did not mean to change them, undo it with:  git restore {}",
                changed.join(" ")
            ),
            Color::Yellow
        )
    );
}

pub fn interactive() -> bool {
    !NO_PAUSE.load(Ordering::Relaxed)
}

#[derive(Clone, Copy)]
pub enum Color {
    Green,
    Red,
    Yellow,
    Cyan,
}

pub fn paint(text: &str, color: Color) -> String {
    if !COLOR.load(Ordering::Relaxed) {
        return text.to_string();
    }
    let code = match color {
        Color::Green => "92",
        Color::Red => "91",
        Color::Yellow => "93",
        Color::Cyan => "96",
    };
    format!("\x1b[{code}m{text}\x1b[0m")
}

pub fn header(number: &str, title: &str) {
    let line = "=".repeat(60);
    println!("\n{}", paint(&line, Color::Cyan));
    println!(
        "{}",
        paint(&format!("Phase {number}: {title}"), Color::Cyan)
    );
    println!("{}", paint(&line, Color::Cyan));
}

/// Read one line from the keyboard; None when input is closed.
pub fn read_line(prompt: &str) -> Option<String> {
    print!("{}", paint(prompt, Color::Cyan));
    io::stdout().flush().ok();
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_lowercase()),
    }
}

/// Enter continues, q stops. Always continues in --no-pause mode.
pub fn pause(next_stage: &str) -> bool {
    if !interactive() {
        return true;
    }
    loop {
        match read_line(&format!("\nPress Enter for {next_stage}, or q to stop: ")) {
            None => {
                println!("\nInput is unavailable; stopping at this checkpoint.");
                return false;
            }
            Some(answer) if answer.is_empty() => return true,
            Some(answer) if ["q", "quit", "n", "no"].contains(&answer.as_str()) => return false,
            Some(_) => println!("Press Enter to continue, or type q to stop."),
        }
    }
}

pub fn ask_yes_no(question: &str) -> bool {
    if !interactive() {
        return false;
    }
    loop {
        match read_line(question) {
            None => return false,
            Some(a) if a == "y" || a == "yes" => return true,
            Some(a) if ["n", "no", "q", "quit"].contains(&a.as_str()) => return false,
            Some(_) => println!("Please enter y or n."),
        }
    }
}

/// Group digits with commas: 50420 → "50,420".
pub fn commas(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
