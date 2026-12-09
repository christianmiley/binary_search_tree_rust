//! Demonstrations and experiments run after the correctness tests pass, plus
//! the data export for the browser explorer. Every measurement walks your
//! BstNode links with a loop (not recursion), so the numbers describe the
//! shape your insert() built, independent of your other methods.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::json::{self, int, obj, J};
use super::ui::{self, commas, paint, Color};
use crate::bst::{load_text, Bst, BstNode};

// Short words keep the terminal drawings narrow. ANIMALS is alphabetical;
// ANIMALS_SHUFFLED is a fixed mixed-up order (the Python version uses the same).
pub const ANIMALS: [&str; 15] = [
    "ant", "bat", "cat", "cow", "dog", "eel", "elk", "emu", "fox", "gnu", "hen", "owl", "pig",
    "ram", "yak",
];
pub const ANIMALS_SHUFFLED: [&str; 15] = [
    "fox", "cat", "owl", "bat", "eel", "hen", "ram", "ant", "dog", "gnu", "pig", "yak", "cow",
    "emu", "elk",
];
const GROW_WORDS: [&str; 9] = [
    "dog", "cat", "fox", "ant", "cow", "elk", "gnu", "cat", "cat",
];
pub const SIZES: [usize; 7] = [100, 200, 400, 800, 1600, 3200, 6400];
const ORDERS: [(&str, &str); 3] = [
    ("sorted", "Sorted"),
    ("nearly", "Nearly sorted"),
    ("shuffled", "Shuffled"),
];
const FOCUS_N: usize = 6400;
const SEED: u64 = 2026;
const CRASH_MAX: usize = 40_000;
const CRASH_STACK: usize = 1 << 20; // 1 MB, the usual size of a Windows program's main stack

// ── Measuring a tree ─────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct NodeRow {
    pub word: String,
    pub count: usize,
    pub depth: usize,
    pub parent: i64,
}

/// Every node in alphabetical order, with its depth and its parent's position
/// in the same list (-1 for the root). Uses an explicit stack, not recursion.
pub fn walk(root: &Option<Box<BstNode>>) -> Vec<NodeRow> {
    let mut rows: Vec<(*const BstNode, NodeRow, Option<*const BstNode>)> = Vec::new();
    let mut stack: Vec<(&BstNode, usize, Option<*const BstNode>)> = Vec::new();
    let mut current = root.as_deref().map(|n| (n, 0, None));
    loop {
        while let Some((node, depth, parent)) = current {
            stack.push((node, depth, parent));
            current = node
                .left
                .as_deref()
                .map(|l| (l, depth + 1, Some(node as *const BstNode)));
        }
        let Some((node, depth, parent)) = stack.pop() else {
            break;
        };
        let row = NodeRow {
            word: node.word.clone(),
            count: node.count,
            depth,
            parent: -1,
        };
        rows.push((node as *const BstNode, row, parent));
        current = node
            .right
            .as_deref()
            .map(|r| (r, depth + 1, Some(node as *const BstNode)));
    }
    let index: HashMap<*const BstNode, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, (p, _, _))| (*p, i))
        .collect();
    rows.into_iter()
        .map(|(_, mut row, parent)| {
            row.parent = parent
                .and_then(|p| index.get(&p))
                .map(|&i| i as i64)
                .unwrap_or(-1);
            row
        })
        .collect()
}

pub struct Stats {
    pub height: i64,
    pub avg: f64,
}

pub fn stats(nodes: &[NodeRow]) -> Stats {
    if nodes.is_empty() {
        return Stats {
            height: -1,
            avg: 0.0,
        };
    }
    let height = nodes.iter().map(|n| n.depth).max().unwrap_or(0) as i64;
    let total: usize = nodes.iter().map(|n| n.depth + 1).sum();
    Stats {
        height,
        avg: total as f64 / nodes.len() as f64,
    }
}

/// Height of a perfectly balanced tree with n nodes.
pub fn best_height(n: usize) -> i64 {
    if n == 0 {
        -1
    } else {
        (usize::BITS - 1 - n.leading_zeros()) as i64
    }
}

/// Average comparisons to find a word in a perfectly balanced n-node tree.
pub fn best_average(n: usize) -> f64 {
    let (mut total, mut level, mut remaining) = (0usize, 0u32, n);
    while remaining > 0 {
        let here = (1usize << level).min(remaining);
        total += here * (level as usize + 1);
        remaining -= here;
        level += 1;
    }
    if n == 0 {
        0.0
    } else {
        total as f64 / n as f64
    }
}

pub fn build<S: AsRef<str>>(words: &[S]) -> Bst {
    let mut tree = Bst::new();
    for w in words {
        tree.insert(w.as_ref());
    }
    tree
}

/// n distinct words whose alphabetical order matches their number order.
pub fn key_words(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("key{i:05}")).collect()
}

/// A small random-number generator (SplitMix64), so no outside crate is needed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// sorted: as given. nearly: n / 20 random pair swaps (5%). shuffled: fully random.
pub fn ordering(words: &[String], kind: &str, seed: u64) -> Vec<String> {
    let mut out = words.to_vec();
    let mut rng = Rng(seed);
    let n = out.len();
    match kind {
        "nearly" => {
            for _ in 0..n / 20 {
                let (i, j) = (rng.below(n), rng.below(n));
                out.swap(i, j);
            }
        }
        "shuffled" => {
            for i in (1..n).rev() {
                let j = rng.below(i + 1);
                out.swap(i, j);
            }
        }
        _ => {}
    }
    out
}

// ── Terminal drawing ─────────────────────────────────────────────────────────

fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse().ok())
        .unwrap_or(100usize)
        .clamp(60, 140)
}

/// Top-down drawing; None if it would be too wide for the terminal.
pub fn draw(nodes: &[NodeRow], show_counts: bool, highlight: Option<&str>) -> Option<Vec<String>> {
    if nodes.is_empty() {
        return Some(vec!["(empty tree)".into()]);
    }
    let labels: Vec<Vec<char>> = nodes
        .iter()
        .map(|n| {
            if show_counts {
                format!("{}({})", n.word, n.count)
            } else {
                n.word.clone()
            }
        })
        .map(|l| l.chars().collect())
        .collect();
    let (mut starts, mut centers, mut x) = (Vec::new(), Vec::new(), 0usize);
    for label in &labels {
        starts.push(x);
        centers.push(x + label.len() / 2);
        x += label.len() + 1;
    }
    let width = x;
    if width > terminal_width() {
        return None;
    }
    let mut left = HashMap::new();
    let mut right = HashMap::new();
    for (i, n) in nodes.iter().enumerate() {
        if n.parent >= 0 {
            let p = n.parent as usize;
            if i < p {
                left.insert(p, i);
            } else {
                right.insert(p, i);
            }
        }
    }
    let max_depth = nodes.iter().map(|n| n.depth).max().unwrap_or(0);
    let mut lines = Vec::new();
    for depth in 0..=max_depth {
        let here: Vec<usize> = (0..nodes.len())
            .filter(|&i| nodes[i].depth == depth)
            .collect();
        let mut row = vec![' '; width];
        let mut lit = None;
        for &i in &here {
            row[starts[i]..starts[i] + labels[i].len()].copy_from_slice(&labels[i]);
            if Some(nodes[i].word.as_str()) == highlight {
                lit = Some(i);
            }
        }
        let text = match lit {
            Some(i) => {
                let (s, e) = (starts[i], starts[i] + labels[i].len());
                let before: String = row[..s].iter().collect();
                let label: String = row[s..e].iter().collect();
                let after: String = row[e..].iter().collect();
                format!(
                    "{before}{}{}",
                    paint(&label, Color::Green),
                    after.trim_end()
                )
            }
            None => row.iter().collect::<String>().trim_end().to_string(),
        };
        lines.push(text);
        let mut links = vec![' '; width];
        let mut any = false;
        for &i in &here {
            let (l, r) = (left.get(&i), right.get(&i));
            if l.is_none() && r.is_none() {
                continue;
            }
            any = true;
            let lo = l.map(|&c| centers[c]).unwrap_or(centers[i]);
            let hi = r.map(|&c| centers[c]).unwrap_or(centers[i]);
            for cell in links.iter_mut().take(hi + 1).skip(lo) {
                *cell = '─';
            }
            if l.is_some() {
                links[lo] = '┌';
            }
            if r.is_some() {
                links[hi] = '┐';
            }
            links[centers[i]] = match (l.is_some(), r.is_some()) {
                (true, true) => '┴',
                (true, false) => '┘',
                _ => '└',
            };
        }
        if any {
            lines.push(links.iter().collect::<String>().trim_end().to_string());
        }
    }
    Some(lines)
}

pub fn show_tree(nodes: &[NodeRow], show_counts: bool, highlight: Option<&str>) {
    match draw(nodes, show_counts, highlight) {
        Some(lines) => lines.iter().for_each(|l| println!("  {l}")),
        None => {
            println!("  (too wide to draw top-down here; listing words by depth instead)");
            for n in nodes {
                println!("  {}{}", "  ".repeat(n.depth), n.word);
            }
        }
    }
}

/// A text bar; a sliver keeps tiny-but-nonzero values visible.
pub fn bar(value: f64, biggest: f64, width: usize) -> String {
    if biggest <= 0.0 {
        return String::new();
    }
    let cells = value / biggest * width as f64;
    let full = cells as usize;
    let tail = if cells - full as f64 >= 0.5 {
        "▌"
    } else if full == 0 && value > 0.0 {
        "▏"
    } else {
        ""
    };
    format!("{}{tail}", "█".repeat(full))
}

fn ask_number(question: &str) -> Option<f64> {
    if !ui::interactive() {
        return None;
    }
    ui::read_line(question)?.replace(',', "").parse().ok()
}

// ── Phase 3: watch the tree grow ─────────────────────────────────────────────

pub fn grow_demo() {
    println!("Watch your insert() build a tree, one word at a time.");
    println!("The newest word is highlighted. Inserting a word that already exists");
    println!("adds 1 to its count instead of creating a node.\n");
    let mut tree = Bst::new();
    let mut seen = Vec::new();
    for (step, word) in GROW_WORDS.iter().enumerate() {
        tree.insert(word);
        let note = if seen.contains(word) {
            "already there, so its count goes up"
        } else {
            "new node"
        };
        seen.push(*word);
        println!(
            "{}",
            paint(
                &format!("Step {}: insert({word:?}) - {note}", step + 1),
                Color::Cyan
            )
        );
        show_tree(&walk(&tree.root), true, Some(word));
        println!();
        if ui::interactive() {
            std::thread::sleep(Duration::from_millis(800));
        }
    }
    let nodes = walk(&tree.root);
    println!(
        "{} unique words, height {}.",
        nodes.len(),
        stats(&nodes).height
    );
    println!("Inorder (left, node, right) reads the bottom-most labels left to right:");
    println!(
        "  {}",
        nodes
            .iter()
            .map(|n| n.word.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
}

// ── Phase 4: sorted vs shuffled ──────────────────────────────────────────────

#[derive(Clone)]
pub struct GrowthRow {
    pub order: &'static str,
    pub n: usize,
    pub height: i64,
    pub avg: f64,
}

pub fn collect_growth() -> Vec<GrowthRow> {
    let mut rows = Vec::new();
    for (kind, _) in ORDERS {
        for n in SIZES {
            let tree = build(&ordering(&key_words(n), kind, SEED));
            let s = stats(&walk(&tree.root));
            rows.push(GrowthRow {
                order: kind,
                n,
                height: s.height,
                avg: s.avg,
            });
        }
    }
    for n in SIZES {
        rows.push(GrowthRow {
            order: "best",
            n,
            height: best_height(n),
            avg: best_average(n),
        });
    }
    rows
}

fn lookup<'a>(rows: &'a [GrowthRow], kind: &str, n: usize) -> Option<&'a GrowthRow> {
    rows.iter().find(|r| r.order == kind && r.n == n)
}

pub fn shape_experiment(data: &mut Data) {
    println!("Same 15 words, two insertion orders.\n");
    for (title, words) in [
        ("Alphabetical order", ANIMALS),
        ("Mixed-up order", ANIMALS_SHUFFLED),
    ] {
        let nodes = walk(&build(&words).root);
        println!(
            "{}",
            paint(&format!("{title}: {}", words.join(", ")), Color::Cyan)
        );
        show_tree(&nodes, false, None);
        println!(
            "  height {}  (best possible for 15 words: {})\n",
            stats(&nodes).height,
            best_height(15)
        );
    }
    println!("Inserting in alphabetical order sends every new word to the right of the last");
    println!("one, so the \"tree\" becomes a chain: really a linked list with extra steps.");

    let n = FOCUS_N;
    let guess = ask_number(&format!(
        "\nPredict: in a {}-word tree built from SORTED input, how many comparisons does\n\
         search() need, on average, to find a word? (Balanced would be about {:.0}.) Your guess: ",
        commas(n),
        best_average(n)
    ));

    println!("\nBuilding trees with your insert() ...");
    let rows = collect_growth();
    println!("\nAverage comparisons to find a word (lower is faster).\n");
    println!(
        "{:>7} | {:>15} | {:>15} | {:>15} | {:>15}",
        "Words", "Sorted", "Nearly sorted", "Shuffled", "Best possible"
    );
    println!(
        "{:>7} | {:>15} | {:>15} | {:>15} | {:>15}",
        "", "height   avg", "height   avg", "height   avg", "height   avg"
    );
    for size in SIZES {
        let cells: Vec<String> = ["sorted", "nearly", "shuffled", "best"]
            .iter()
            .map(|kind| {
                lookup(&rows, kind, size)
                    .map(|r| format!("{:>6} {:>8.1}", r.height, r.avg))
                    .unwrap_or_default()
            })
            .collect();
        println!("{:>7} | {}", commas(size), cells.join(" | "));
    }
    println!("\nNearly sorted depends on luck: which 5% of the words got swapped. A different");
    println!("set of swaps can make the same size twice as deep, or half as deep, so that");
    println!("column doesn't climb smoothly like the others.");

    println!(
        "{}",
        paint(
            &format!("\nAverage comparisons per search, {} words:", commas(n)),
            Color::Cyan
        )
    );
    let chart: Vec<(&str, f64)> = ORDERS
        .iter()
        .chain([("best", "Best possible")].iter())
        .filter_map(|(kind, label)| lookup(&rows, kind, n).map(|r| (*label, r.avg)))
        .collect();
    let biggest = chart.iter().map(|(_, v)| *v).fold(0.0, f64::max);
    for (label, value) in &chart {
        println!("  {label:<14} {} {value:.1}", bar(*value, biggest, 40));
    }
    if let (Some(g), Some(row)) = (guess, lookup(&rows, "sorted", n)) {
        println!("\nYou guessed {g}; your tree needed {:.1}. In a chain, the average word sits halfway down.", row.avg);
    }
    data.growth = Some(rows);

    stopwatch(n);
    data.crash = Some(crash_demo());
    println!("\nShuffling usually gives a bushy tree, but nothing guarantees it, and real");
    println!("data often arrives nearly sorted. Self-balancing trees (AVL, red-black) fix");
    println!("this by reshaping themselves as they go: a great next topic.");
}

fn stopwatch(n: usize) {
    let words = key_words(n);
    let mut times = Vec::new();
    for kind in ["sorted", "shuffled"] {
        let tree = build(&ordering(&words, kind, SEED));
        let start = Instant::now();
        for w in &words {
            std::hint::black_box(tree.search(w));
        }
        times.push(start.elapsed().as_secs_f64());
    }
    println!(
        "{}",
        paint(
            &format!(
                "\nStopwatch: your search() looking up all {} words, once each",
                commas(n)
            ),
            Color::Cyan
        )
    );
    println!("  sorted-built tree:   {:9.2} ms", times[0] * 1000.0);
    println!("  shuffled-built tree: {:9.2} ms", times[1] * 1000.0);
    if times[1] > 0.0 {
        println!(
            "  about {:.0} times slower, same words, same code; only the shape changed.",
            times[0] / times[1]
        );
    }
}

// ── The crash test (runs in a child process with a normal-size stack) ────────

pub struct Crash {
    pub reached: usize,
}

/// Child side: insert sorted words on a 1 MB stack, reporting progress, until
/// the stack overflows (which ends this process) or CRASH_MAX is reached.
pub fn crash_test_child() {
    let worker = std::thread::Builder::new()
        .stack_size(CRASH_STACK)
        .spawn(|| {
            let start = Instant::now();
            let mut tree = Bst::new();
            for (i, w) in key_words(CRASH_MAX).iter().enumerate() {
                tree.insert(w);
                if (i + 1) % 100 == 0 {
                    println!("{}", i + 1);
                }
                if start.elapsed() > Duration::from_secs(20) {
                    println!("SLOW {}", i + 1);
                    return;
                }
            }
            println!("DONE");
        });
    if let Ok(handle) = worker {
        let _ = handle.join();
    }
}

/// Parent side. Returns Some(Crash) if the child's stack overflowed.
fn crash_demo() -> Option<Crash> {
    println!(
        "{}",
        paint(
            "\nCrash test: inserting sorted words, with the usual 1 MB stack",
            Color::Cyan
        )
    );
    println!("  (The experiments above ran with a much bigger stack so they could finish.)");
    let result = run_crash_child();
    match &result {
        Some(c) => {
            println!(
                "  Stack overflow after about {} words! Each recursive call waits on the next",
                commas(c.reached)
            );
            println!(
                "  one, and every waiting call takes up room on the stack. A sorted tree needs"
            );
            println!(
                "  one call per level, so the stack ran out. A shuffled tree of the same words"
            );
            println!("  is only about 30 levels tall.");
        }
        None => {
            println!(
                "  No crash after {} words: your insert() might use a loop instead of",
                commas(CRASH_MAX)
            );
            println!("  recursion. The tree is still one long chain, so every search walks it.");
        }
    }
    result
}

/// The crash test without any printing (for the explorer data).
pub fn collect_crash() -> Option<Crash> {
    run_crash_child()
}

fn run_crash_child() -> Option<Crash> {
    let exe = std::env::current_exe().ok()?;
    let mut child = Command::new(exe)
        .arg("--crash-test")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let mut stderr = child.stderr.take()?;
    let mut reached = 0;
    let mut finished = false;
    for line in BufReader::new(child.stdout.take()?)
        .lines()
        .map_while(Result::ok)
    {
        if let Ok(count) = line.trim().parse::<usize>() {
            reached = count;
        } else {
            finished = true;
        }
    }
    let mut err = String::new();
    let _ = stderr.read_to_string(&mut err);
    let _ = child.wait();
    if !finished && err.contains("overflowed its stack") {
        Some(Crash { reached })
    } else {
        None
    }
}

// ── Phase 5: real texts ──────────────────────────────────────────────────────

pub struct TextRow {
    pub name: String,
    pub total: usize,
    pub unique: usize,
    pub top: Vec<(String, usize)>,
    pub nodes: Vec<NodeRow>,
    pub stats: Stats,
    pub alpha: Stats,
}

pub fn collect_text(path: &Path) -> Result<TextRow, String> {
    let words = load_text(&path.to_string_lossy()).map_err(|e| e.to_string())?;
    let tree = build(&words);
    let nodes = walk(&tree.root);
    let alphabetical: Vec<&str> = nodes.iter().map(|n| n.word.as_str()).collect();
    let alpha = stats(&walk(&build(&alphabetical).root));
    Ok(TextRow {
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        total: words.len(),
        unique: nodes.len(),
        top: tree.most_frequent(10),
        stats: stats(&nodes),
        nodes,
        alpha,
    })
}

pub fn collect_texts() -> Result<Vec<TextRow>, String> {
    super::cases::text_paths()
        .iter()
        .map(|p| collect_text(p))
        .collect()
}

pub fn text_report(data: &mut Data) {
    let rows = match collect_texts() {
        Ok(rows) => rows,
        Err(e) => {
            println!("Could not read the texts: {e}");
            return;
        }
    };
    for row in &rows {
        println!(
            "{}",
            paint(
                &format!(
                    "\n{}: {} words, {} unique",
                    row.name,
                    commas(row.total),
                    commas(row.unique)
                ),
                Color::Cyan
            )
        );
        let biggest = row.top.first().map(|p| p.1).unwrap_or(1) as f64;
        for (word, count) in &row.top {
            println!(
                "  {word:<10} {} {}",
                bar(*count as f64, biggest, 30),
                commas(*count)
            );
        }
    }
    println!(
        "{}",
        paint(
            "\nTree shape: words inserted in reading order vs alphabetical order",
            Color::Cyan
        )
    );
    println!(
        "{:<16}{:>8} | {:>17} | {:>17} | {:>17}",
        "Text", "Unique", "Reading order", "Alphabetical", "Best possible"
    );
    println!(
        "{:<16}{:>8} | {:>17} | {:>17} | {:>17}",
        "", "", "height     avg", "height     avg", "height     avg"
    );
    for row in &rows {
        println!(
            "{:<16}{:>8} | {:>7} {:>9.1} | {:>7} {:>9.1} | {:>7} {:>9.1}",
            row.name,
            commas(row.unique),
            row.stats.height,
            row.stats.avg,
            row.alpha.height,
            row.alpha.avg,
            best_height(row.unique),
            best_average(row.unique)
        );
    }
    println!("\nReading order mixes the alphabet up naturally, so real text builds a fairly");
    println!("bushy tree. Feed the same words back in alphabetically (say, from inorder())");
    println!("and the tree collapses into a chain.");
    data.texts = Some(rows);
}

// ── Phase 6: the browser explorer ────────────────────────────────────────────

#[derive(Default)]
pub struct Data {
    pub small: Option<Vec<(&'static str, Vec<&'static str>, Vec<NodeRow>)>>,
    pub growth: Option<Vec<GrowthRow>>,
    pub crash: Option<Option<Crash>>,
    pub texts: Option<Vec<TextRow>>,
}

pub fn collect_small() -> Vec<(&'static str, Vec<&'static str>, Vec<NodeRow>)> {
    vec![
        ("sorted", ANIMALS.to_vec(), walk(&build(&ANIMALS).root)),
        (
            "shuffled",
            ANIMALS_SHUFFLED.to_vec(),
            walk(&build(&ANIMALS_SHUFFLED).root),
        ),
    ]
}

/// Fill in anything the phases haven't measured yet.
pub fn collect_all(data: &mut Data) {
    if data.small.is_none() {
        data.small = Some(collect_small());
    }
    if data.growth.is_none() {
        data.growth = Some(collect_growth());
    }
    if data.crash.is_none() {
        data.crash = Some(run_crash_child());
    }
    if data.texts.is_none() {
        if let Ok(rows) = collect_texts() {
            data.texts = Some(rows);
        }
    }
}

fn nodes_json(nodes: &[NodeRow]) -> J {
    J::Arr(
        nodes
            .iter()
            .map(|n| {
                J::Arr(vec![
                    json::s(&n.word),
                    int(n.count),
                    int(n.depth),
                    J::Int(n.parent),
                ])
            })
            .collect(),
    )
}

fn pairs_json(pairs: &[(String, usize)]) -> J {
    J::Arr(
        pairs
            .iter()
            .map(|(w, c)| J::Arr(vec![json::s(w), int(*c)]))
            .collect(),
    )
}

fn data_json(data: &Data, error: Option<&str>) -> J {
    let mut fields: Vec<(&str, J)> = vec![
        ("language", json::s("Rust")),
        ("generated", json::s(&now_utc())),
    ];
    if let Some(small) = &data.small {
        fields.push((
            "small",
            J::Obj(
                small
                    .iter()
                    .map(|(kind, order, nodes)| {
                        (
                            kind.to_string(),
                            obj(vec![
                                ("order", J::Arr(order.iter().map(|w| json::s(w)).collect())),
                                ("nodes", nodes_json(nodes)),
                            ]),
                        )
                    })
                    .collect(),
            ),
        ));
    }
    if let Some(rows) = &data.growth {
        fields.push((
            "growth",
            J::Arr(
                rows.iter()
                    .map(|r| {
                        obj(vec![
                            ("order", json::s(r.order)),
                            ("n", int(r.n)),
                            ("crashed", J::Bool(false)),
                            ("height", J::Int(r.height)),
                            ("avg", J::Num(r.avg)),
                        ])
                    })
                    .collect(),
            ),
        ));
    }
    if let Some(crash) = &data.crash {
        fields.push((
            "crash",
            match crash {
                Some(c) => obj(vec![
                    ("n", int(c.reached)),
                    ("error", json::s("a stack overflow (1 MB stack)")),
                ]),
                None => J::Null,
            },
        ));
    }
    if let Some(rows) = &data.texts {
        fields.push((
            "texts",
            J::Arr(
                rows.iter()
                    .map(|r| {
                        obj(vec![
                            ("name", json::s(&r.name)),
                            ("total", int(r.total)),
                            ("unique", int(r.unique)),
                            ("top", pairs_json(&r.top)),
                            ("best", J::Int(best_height(r.unique))),
                            ("best_avg", J::Num(best_average(r.unique))),
                            ("nodes", nodes_json(&r.nodes)),
                            ("height", J::Int(r.stats.height)),
                            ("avg", J::Num(r.stats.avg)),
                            ("alpha_height", J::Int(r.alpha.height)),
                            ("alpha_avg", J::Num(r.alpha.avg)),
                        ])
                    })
                    .collect(),
            ),
        ));
    }
    if let Some(e) = error {
        fields.push(("error", json::s(e)));
    }
    obj(fields)
}

/// "2026-12-09 15:04 UTC", computed without an outside date crate.
fn now_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60
    )
}

pub fn explorer_dir() -> PathBuf {
    Path::new(super::PROJECT_DIR).join("explorer")
}

pub fn write_explorer_data(data: &Data, error: Option<&str>) -> std::io::Result<PathBuf> {
    let path = explorer_dir().join("your_trees.js");
    let text = format!(
        "// Written by the Rust test runner from YOUR tree. Regenerate with: cargo run --bin explore\n\
         window.BST_DATA = {};\n",
        data_json(data, error).render());
    std::fs::write(&path, text)?;
    Ok(path)
}

/// "file:///C:/Users/..." for a local path, with unusual characters %-encoded.
fn file_uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut uri = String::from(if text.starts_with('/') {
        "file://"
    } else {
        "file:///"
    });
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/:".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

/// One value from the Windows registry, using the built-in `reg` command.
fn registry_value(key: &str, value: Option<&str>) -> Option<String> {
    let mut command = Command::new("reg");
    command.args(["query", key]);
    match value {
        Some(name) => command.args(["/v", name]),
        None => command.arg("/ve"),
    };
    let out = command.stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let line = text.lines().find(|l| l.contains("REG_SZ"))?;
    Some(line.split_once("REG_SZ")?.1.trim().to_string())
}

/// Windows only: open the page with the default web browser. Opening the .html
/// file directly would use whatever app opens .html files, often a code editor.
fn open_with_default_browser(page: &Path) -> bool {
    let choice =
        r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice";
    let Some(prog_id) = registry_value(choice, Some("ProgId")) else {
        return false;
    };
    let Some(command) = registry_value(&format!(r"HKCR\{prog_id}\shell\open\command"), None) else {
        return false;
    };
    // e.g.  "C:\...\chrome.exe" --single-argument %1
    let (exe, rest) = match command.strip_prefix('"').and_then(|c| c.split_once('"')) {
        Some((exe, rest)) => (exe.to_string(), rest.to_string()),
        None => match command.split_once(' ') {
            Some((exe, rest)) => (exe.to_string(), rest.to_string()),
            None => (command.clone(), String::new()),
        },
    };
    if !rest.contains("%1") {
        return false;
    }
    let uri = file_uri(page);
    let args: Vec<String> = rest
        .split_whitespace()
        .map(|a| a.trim_matches('"').replace("%1", &uri))
        .collect();
    Command::new(exe).args(args).spawn().is_ok()
}

pub fn open_explorer(data: &Data, error: Option<&str>) {
    if let Err(e) = write_explorer_data(data, error) {
        println!("Could not write explorer/your_trees.js: {e}");
        return;
    }
    let page = explorer_dir().join("bst_explorer.html");
    println!("Explorer page: {}", page.display());
    if std::env::var_os("BST_NO_BROWSER").is_some() {
        println!("(BST_NO_BROWSER is set, so the browser was not opened.)");
        return;
    }
    let opened = if cfg!(target_os = "windows") {
        open_with_default_browser(&page) || Command::new("explorer").arg(&page).spawn().is_ok()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(&page).spawn().is_ok()
    } else {
        Command::new("xdg-open").arg(&page).spawn().is_ok()
    };
    if opened {
        println!("It should open in your web browser now. If not, open that file yourself.");
    } else {
        println!("Open that file in your web browser (double-click it in your file explorer).");
    }
    println!("Run `cargo run --bin explore` any time to rebuild it from your latest code.");
}
