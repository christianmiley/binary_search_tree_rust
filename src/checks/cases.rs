//! Every test case. Unit tests build their trees directly from BstNode values
//! (never with your insert), so each method can be tested on its own.

use std::collections::BTreeMap;
use std::fmt::Debug;

use crate::bst::{load_text, top_n, Bst, BstNode};

pub type Check = Box<dyn Fn() -> Result<(), String>>;

pub struct Case {
    pub label: String,
    pub check: Check,
}

fn case(label: impl Into<String>, check: impl Fn() -> Result<(), String> + 'static) -> Case {
    Case {
        label: label.into(),
        check: Box::new(check),
    }
}

/// The five core groups, in the order the runner shows them.
pub const CORE_GROUPS: [&str; 5] = ["insert", "search", "inorder", "height", "frequency"];

pub fn group(name: &str) -> Vec<Case> {
    match name {
        "insert" => insert_cases(),
        "search" => search_cases(),
        "inorder" => inorder_cases(),
        "height" => height_cases(),
        "frequency" => frequency_cases(),
        "integration" => vec![case("Insert, query, traverse, rank", integration)],
        "texts" => text_cases(),
        "bonus" => bonus_cases(),
        _ => Vec::new(),
    }
}

// ── Building known trees ─────────────────────────────────────────────────────

type Link = Option<Box<BstNode>>;

fn n(word: &str, count: usize, left: Link, right: Link) -> Link {
    let mut node = BstNode::new(word);
    node.count = count;
    node.left = left;
    node.right = right;
    Some(Box::new(node))
}

fn leaf(word: &str) -> Link {
    n(word, 1, None, None)
}

fn fixture(kind: &str) -> Bst {
    let (root, size) = match kind {
        "empty" => (None, 0),
        "single" => (n("dog", 4, None, None), 1),
        "mixed" => (
            n(
                "dog",
                3,
                n("bat", 2, leaf("ant"), n("cat", 4, None, None)),
                n("fox", 5, n("elk", 2, None, None), leaf("gnu")),
            ),
            7,
        ),
        "left" => (
            n(
                "dog",
                1,
                n("cat", 1, n("bat", 1, leaf("ant"), None), None),
                None,
            ),
            4,
        ),
        "right" => (
            n(
                "ant",
                1,
                None,
                n("bat", 1, None, n("cat", 1, None, leaf("dog"))),
            ),
            4,
        ),
        "left_deep" => (
            n(
                "mango",
                1,
                n("apple", 1, None, n("banana", 1, None, leaf("kiwi"))),
                leaf("zebra"),
            ),
            5,
        ),
        "right_deep" => (
            n(
                "dog",
                1,
                leaf("cat"),
                n("zebra", 1, n("mango", 1, leaf("kiwi"), None), None),
            ),
            5,
        ),
        other => panic!("unknown fixture {other}"),
    };
    let mut tree = Bst::new();
    tree.root = root;
    tree.size = size;
    tree
}

fn pairs(items: &[(&str, usize)]) -> Vec<(String, usize)> {
    items.iter().map(|(w, c)| (w.to_string(), *c)).collect()
}

const MIXED: [(&str, usize); 7] = [
    ("ant", 1),
    ("bat", 2),
    ("cat", 4),
    ("dog", 3),
    ("elk", 2),
    ("fox", 5),
    ("gnu", 1),
];

// ── Checking a tree's structure ──────────────────────────────────────────────

type Snapshot = (Vec<(String, String, usize)>, usize);

/// Every node as (path, word, count), plus size. Also checks the BST rule
/// against all ancestors, not just the parent. Uses a loop, not recursion.
fn snapshot(tree: &Bst) -> Result<Snapshot, String> {
    let mut rows = Vec::new();
    let mut pending: Vec<(&Link, String, Option<String>, Option<String>)> =
        vec![(&tree.root, "root".to_string(), None, None)];
    while let Some((link, path, low, high)) = pending.pop() {
        let Some(node) = link else { continue };
        if rows.len() >= 200 {
            return Err("Unexpectedly many nodes in a small test tree".into());
        }
        if let Some(low) = &low {
            if node.word <= *low {
                return Err(format!("{path}: {:?} must come after {low:?}", node.word));
            }
        }
        if let Some(high) = &high {
            if node.word >= *high {
                return Err(format!("{path}: {:?} must come before {high:?}", node.word));
            }
        }
        if node.count == 0 {
            return Err(format!("{path}: count must be at least 1"));
        }
        rows.push((path.clone(), node.word.clone(), node.count));
        pending.push((
            &node.right,
            format!("{path}.right"),
            Some(node.word.clone()),
            high,
        ));
        pending.push((
            &node.left,
            format!("{path}.left"),
            low,
            Some(node.word.clone()),
        ));
    }
    Ok((rows, tree.size))
}

fn tree_differences(got: &Snapshot, expected: &Snapshot) -> Vec<String> {
    let have: BTreeMap<_, _> = got
        .0
        .iter()
        .map(|(p, w, c)| (p.clone(), (w.clone(), *c)))
        .collect();
    let want: BTreeMap<_, _> = expected
        .0
        .iter()
        .map(|(p, w, c)| (p.clone(), (w.clone(), *c)))
        .collect();
    let mut paths: Vec<&String> = have.keys().chain(want.keys()).collect();
    paths.sort_by_key(|p| (p.matches('.').count(), (*p).clone()));
    paths.dedup();
    let label = |(w, c): &(String, usize)| format!("{w}({c})");
    let mut lines = Vec::new();
    for path in paths {
        match (have.get(path), want.get(path)) {
            (None, Some(w)) => lines.push(format!(
                "{path}: expected {}, but there is no node here",
                label(w)
            )),
            (Some(h), None) => {
                lines.push(format!("{path}: expected no node, but found {}", label(h)))
            }
            (Some(h), Some(w)) if h != w => {
                lines.push(format!("{path}: expected {}, got {}", label(w), label(h)))
            }
            _ => {}
        }
    }
    if got.1 != expected.1 {
        lines.push(format!("size: expected {}, got {}", expected.1, got.1));
    }
    lines
}

/// `repeats`: the test inserted a word that was already in the tree.
fn expect_tree(
    tree: &Bst,
    rows: Vec<(String, String, usize)>,
    detail: &str,
    repeats: bool,
) -> Result<(), String> {
    let got = snapshot(tree)?;
    let size = rows.len();
    let mut lines = tree_differences(&got, &(rows, size));
    if lines.is_empty() {
        return Ok(());
    }
    if got.0.is_empty() && size > 0 {
        lines.push("hint: the tree is still empty; is the new node stored in self.root?".into());
    }
    if repeats && got.1 > size {
        lines.push(
            "hint: size went up for a word that was already in the tree; only a NEW node should add 1"
                .into(),
        );
    }
    Err(format!("{detail}\n    {}", lines.join("\n    ")))
}

fn equal<T: PartialEq + Debug>(got: T, expected: T, detail: &str) -> Result<(), String> {
    if got == expected {
        Ok(())
    } else {
        Err(format!(
            "{detail}\n    expected: {expected:?}\n    got:      {got:?}"
        ))
    }
}

/// For long lists: report the first position that differs instead of the whole list.
fn same_list(
    got: &[(String, usize)],
    expected: &[(String, usize)],
    detail: &str,
) -> Result<(), String> {
    if got == expected {
        return Ok(());
    }
    let i = got
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .unwrap_or(got.len().min(expected.len()));
    Err(format!(
        "{detail}\n    lengths: expected {}, got {}\n    first difference at position {i}: expected {:?}, got {:?}",
        expected.len(), got.len(), expected.get(i), got.get(i)))
}

fn rows(items: &[(&str, &str, usize)]) -> Vec<(String, String, usize)> {
    items
        .iter()
        .map(|(p, w, c)| (p.to_string(), w.to_string(), *c))
        .collect()
}

// ── insert ───────────────────────────────────────────────────────────────────

fn insert_cases() -> Vec<Case> {
    fn fresh(
        words: &[&'static str],
        expected: Vec<(String, String, usize)>,
    ) -> impl Fn() -> Result<(), String> {
        let words = words.to_vec();
        move || {
            let mut tree = Bst::new();
            for w in &words {
                tree.insert(w);
            }
            let mut unique = words.clone();
            unique.sort();
            unique.dedup();
            expect_tree(
                &tree,
                expected.clone(),
                "Stored nodes, counts, links, and size",
                unique.len() < words.len(),
            )
        }
    }
    let mut cases = vec![
        case(
            "First word becomes root",
            fresh(&["dog"], rows(&[("root", "dog", 1)])),
        ),
        case(
            "Left and right children",
            fresh(
                &["dog", "cat", "fox"],
                rows(&[
                    ("root", "dog", 1),
                    ("root.left", "cat", 1),
                    ("root.right", "fox", 1),
                ]),
            ),
        ),
        case(
            "Repeated root: count grows, size stays one",
            fresh(&["dog", "dog", "dog", "dog"], rows(&[("root", "dog", 4)])),
        ),
    ];
    for (word, path) in [
        ("dog", "root"),
        ("cat", "root.left.right"),
        ("elk", "root.right.left"),
    ] {
        cases.push(case(
            format!("Duplicate {word} preserves structure"),
            move || {
                let mut tree = fixture("mixed");
                let (before, _) = snapshot(&tree)?;
                let expected = before
                    .into_iter()
                    .map(|(p, w, c)| {
                        let bump = (p == path) as usize;
                        (p, w, c + bump)
                    })
                    .collect();
                tree.insert(word);
                expect_tree(
                    &tree,
                    expected,
                    "Stored nodes, counts, links, and size",
                    true,
                )
            },
        ));
    }
    for (word, path) in [
        ("cow", "root.left.right.right"),
        ("emu", "root.right.left.right"),
        ("aardvark", "root.left.left.left"),
        ("zebra", "root.right.right.right"),
    ] {
        cases.push(case(format!("Attach new {word} at {path}"), move || {
            let mut tree = fixture("mixed");
            let (mut expected, _) = snapshot(&tree)?;
            expected.push((path.to_string(), word.to_string(), 1));
            tree.insert(word);
            expect_tree(
                &tree,
                expected,
                "New node placement; existing nodes preserved",
                false,
            )
        }));
    }
    for (words, direction) in [
        (["ant", "bat", "cat", "dog"], ".right"),
        (["dog", "cat", "bat", "ant"], ".left"),
    ] {
        let expected = words
            .iter()
            .enumerate()
            .map(|(i, w)| (format!("root{}", direction.repeat(i)), w.to_string(), 1))
            .collect();
        cases.push(case(
            format!("Chain in {} direction", &direction[1..]),
            fresh(&words, expected),
        ));
    }
    cases
}

// ── search ───────────────────────────────────────────────────────────────────

fn search_cases() -> Vec<Case> {
    let mut list: Vec<(&str, &str, usize)> = vec![
        ("empty", "dog", 0),
        ("single", "dog", 4),
        ("single", "ant", 0),
    ];
    for (word, count) in MIXED {
        list.push(("mixed", word, count));
    }
    for word in ["aardvark", "cow", "emu", "zebra"] {
        list.push(("mixed", word, 0));
    }
    list.into_iter()
        .map(|(kind, word, count)| {
            let label = if kind == "mixed" {
                format!("Known tree: {word}")
            } else {
                format!("{kind}: {word}")
            };
            case(label, move || {
                equal(
                    fixture(kind).search(word),
                    count,
                    &format!("search({word:?}) on the {kind} tree"),
                )
            })
        })
        .collect()
}

// ── inorder ──────────────────────────────────────────────────────────────────

fn inorder_cases() -> Vec<Case> {
    let chain = pairs(&[("ant", 1), ("bat", 1), ("cat", 1), ("dog", 1)]);
    let list = vec![
        ("empty", Vec::new()),
        ("single", pairs(&[("dog", 4)])),
        ("mixed", pairs(&MIXED)),
        ("left", chain.clone()),
        ("right", chain),
    ];
    list.into_iter()
        .map(|(kind, expected)| {
            case(format!("{kind} tree"), move || {
                let tree = fixture(kind);
                let got = tree.inorder();
                if got.is_empty() && !expected.is_empty() {
                    return equal(got, expected.clone(), "inorder() first call").map_err(|e| {
                        format!(
                            "{e}\n    hint: an empty list. Does inorder() call Self::inorder_recursive(&self.root, &mut result)?"
                        )
                    });
                }
                equal(got, expected.clone(), "inorder() first call")?;
                equal(
                    tree.inorder(),
                    expected.clone(),
                    "inorder() called a second time",
                )
            })
        })
        .collect()
}

// ── height ───────────────────────────────────────────────────────────────────

fn height_cases() -> Vec<Case> {
    [
        ("empty", -1),
        ("single", 0),
        ("mixed", 2),
        ("left", 3),
        ("right", 3),
        ("left_deep", 3),
        ("right_deep", 3),
    ]
    .into_iter()
    .map(|(kind, expected)| {
        case(format!("{kind} tree"), move || {
            equal(
                fixture(kind).height(),
                expected,
                &format!("Height of the {kind} tree (count edges)"),
            )
        })
    })
    .collect()
}

// ── top_n ────────────────────────────────────────────────────────────────────

fn frequency_cases() -> Vec<Case> {
    let ranked = pairs(&[
        ("fox", 5),
        ("cat", 4),
        ("dog", 3),
        ("bat", 2),
        ("elk", 2),
        ("ant", 1),
        ("gnu", 1),
    ]);
    let mut list: Vec<(String, Vec<(String, usize)>, usize, Vec<(String, usize)>)> = Vec::new();
    for count in [0, 1, 2, 4, 7, 100] {
        let expected = ranked[..count.min(ranked.len())].to_vec();
        list.push((
            format!("Mixed counts, n={count}"),
            pairs(&MIXED),
            count,
            expected,
        ));
    }
    list.push(("Empty list".into(), Vec::new(), 5, Vec::new()));
    list.push((
        "Single word".into(),
        pairs(&[("dog", 4)]),
        3,
        pairs(&[("dog", 4)]),
    ));
    list.push((
        "All counts tied: alphabetical order".into(),
        pairs(&[("ant", 2), ("cat", 2), ("dog", 2)]),
        2,
        pairs(&[("ant", 2), ("cat", 2)]),
    ));
    list.into_iter()
        .map(|(label, input, count, expected)| {
            case(label, move || {
                let detail = format!("top_n({input:?}, {count})");
                equal(top_n(input.clone(), count), expected.clone(), &detail)
            })
        })
        .collect()
}

// ── integration: your real methods together ──────────────────────────────────

fn integration() -> Result<(), String> {
    let mut tree = Bst::new();
    for w in ["dog", "cat", "fox", "ant", "cow", "dog", "cat", "dog"] {
        tree.insert(w);
    }
    equal(tree.size(), 5, "Unique words after insertion")?;
    equal(
        tree.search("dog"),
        3,
        "Search for a word inserted three times",
    )?;
    equal(tree.search("zebra"), 0, "Search for a missing word")?;
    equal(
        tree.inorder(),
        pairs(&[("ant", 1), ("cat", 2), ("cow", 1), ("dog", 3), ("fox", 1)]),
        "Real insert + inorder",
    )?;
    equal(tree.height(), 2, "Real insert + height")?;
    equal(
        tree.most_frequent(3),
        pairs(&[("dog", 3), ("cat", 2), ("ant", 1)]),
        "most_frequent(3): real insert + inorder + top_n",
    )
}

// ── real texts: compare with an independent count ────────────────────────────

pub fn text_paths() -> Vec<std::path::PathBuf> {
    let dir = std::path::Path::new(super::PROJECT_DIR).join("texts");
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "txt"));
    paths.sort();
    paths
}

fn text_cases() -> Vec<Case> {
    text_paths()
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            case(name, move || {
                let words = load_text(&path.to_string_lossy()).map_err(|e| e.to_string())?;
                let mut tree = Bst::new();
                for w in &words {
                    tree.insert(w);
                }
                let mut counts: BTreeMap<String, usize> = BTreeMap::new();
                for w in &words {
                    *counts.entry(w.clone()).or_default() += 1;
                }
                let alphabetical: Vec<(String, usize)> = counts.into_iter().collect();
                let mut ranked = alphabetical.clone();
                ranked.sort_by(|a, b| b.1.cmp(&a.1));
                ranked.truncate(10);
                equal(tree.size(), alphabetical.len(), "Unique-word count")?;
                same_list(
                    &tree.inorder(),
                    &alphabetical,
                    "inorder() vs an independent alphabetical count",
                )?;
                equal(tree.most_frequent(10), ranked, "most_frequent(10)")
            })
        })
        .collect()
}

// ── bonus ────────────────────────────────────────────────────────────────────

fn bonus_cases() -> Vec<Case> {
    let pre = pairs(&[
        ("dog", 3),
        ("bat", 2),
        ("ant", 1),
        ("cat", 4),
        ("fox", 5),
        ("elk", 2),
        ("gnu", 1),
    ]);
    let post = pairs(&[
        ("ant", 1),
        ("cat", 4),
        ("bat", 2),
        ("elk", 2),
        ("gnu", 1),
        ("fox", 5),
        ("dog", 3),
    ]);
    let mut cases = Vec::new();
    for (method, mixed) in [("preorder", pre), ("postorder", post)] {
        for (kind, expected) in [
            ("empty", Vec::new()),
            ("single", pairs(&[("dog", 4)])),
            ("mixed", mixed.clone()),
        ] {
            cases.push(case(format!("{method}: {kind} tree"), move || {
                let tree = fixture(kind);
                let got = if method == "preorder" {
                    tree.preorder()
                } else {
                    tree.postorder()
                };
                equal(got, expected.clone(), &format!("{method}()"))
            }));
        }
    }
    cases
}
