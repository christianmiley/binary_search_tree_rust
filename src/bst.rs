//! ============================================================================
//!  bst.rs  —  Binary Search Tree: Word Frequency Analyzer        (YOU WORK HERE)
//! ============================================================================
//!
//!  A Binary Search Tree (BST) keeps one rule at every node:
//!    - everything in the LEFT subtree comes BEFORE the node's word
//!    - everything in the RIGHT subtree comes AFTER the node's word
//!
//!  So an IN-ORDER traversal (left → node → right) visits words alphabetically.
//!  Each node also counts how many times its word was inserted.
//!
//!               dog (1)              inorder: ant, cat, cow, dog, fox
//!              /       \
//!           cat (1)   fox (1)
//!           /    \
//!        ant (1) cow (1)
//!
//!  YOUR TASKS  (recommended order; each has its own test group)
//!    [ ] insert(word)        add a word; if it is already there, add 1 to its count
//!    [ ] search(word)        return a word's count (0 if it is not in the tree)
//!    [ ] inorder()           every (word, count) pair in alphabetical order
//!    [ ] height()            number of edges on the longest root-to-leaf path
//!    [ ] top_n(pairs, n)     the n pairs with the biggest counts
//!    [ ] most_frequent(n)    top_n of this tree's inorder() pairs
//!
//!  Replace each `todo!()` with your code. Until then, `todo!()` lets the file
//!  compile and the tests report "not implemented yet". The tests build their
//!  own trees, so the search tests work even before insert() does.
//!
//!  Fill in the function bodies, but keep every `fn` line exactly as it is: the
//!  tests call these functions as declared. If a compiler error points into
//!  src/checks or src/bin (files you don't edit), a `fn` line was changed.
//!
//!  CHECKING YOUR WORK
//!    cargo run                     quick demo (src/main.rs)
//!    cargo run --bin test_runner   full guided tests, then the tree experiments
//!    cargo run --bin explore       interactive explorer in your web browser
//!
//!  Need a refresher?
//!    Box (a pointer to the heap):  https://doc.rust-lang.org/book/ch15-01-box.html
//!    Option (Some or None):        https://doc.rust-lang.org/std/option/enum.Option.html
//!    match:                        https://doc.rust-lang.org/book/ch06-02-match.html
//!    References and borrowing:     https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
//! ============================================================================

// This line hides warnings about unused variables while the todo!()s are still
// here. Rust still warns about helpers that nothing calls yet ("never used"):
// that warning is a to-do list, and it shrinks as you connect each helper.
// Delete this line when you finish, then fix any warnings that appear.
#![allow(unused_variables, unused_imports, unused_mut)]

use std::cmp::Ordering;

// ── Pre-written ──────────────────────────────────────────────────────────────

/// One node of the tree: a word, how many times it was inserted, and two children.
/// `Option<Box<BstNode>>` means "maybe a child": `None` (no child) or
/// `Some(boxed_node)`. The Box puts the child on the heap so the struct has a
/// fixed size even though it contains more of itself.
#[derive(Debug)]
pub struct BstNode {
    pub word: String,
    pub count: usize,
    pub left: Option<Box<BstNode>>,
    pub right: Option<Box<BstNode>>,
}

impl BstNode {
    pub fn new(word: &str) -> Self {
        BstNode {
            word: word.to_string(),
            count: 1,
            left: None,
            right: None,
        }
    }
}

/// Read a text file and return its words, lowercased, with punctuation removed
/// from the ends of words. Dashes separate words; apostrophes inside words stay.
pub fn load_text(path: &str) -> std::io::Result<Vec<String>> {
    let mut raw = std::fs::read_to_string(path)?.to_lowercase();
    for (fancy, plain) in [
        ("’", "'"),
        ("‘", "'"),
        ("“", "\""),
        ("”", "\""),
        ("—", " "),
        ("–", " "),
        ("--", " "),
    ] {
        raw = raw.replace(fancy, plain);
    }
    Ok(raw
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| c.is_ascii_punctuation())
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect())
}

/// The tree itself: the root (if any) and how many UNIQUE words it holds.
#[derive(Debug, Default)]
pub struct Bst {
    pub root: Option<Box<BstNode>>,
    pub size: usize,
}

impl Bst {
    pub fn new() -> Self {
        Bst {
            root: None,
            size: 0,
        }
    }

    /// Number of unique words in the tree.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Print the tree sideways: root on the left, right children above,
    /// left children below. The test runner draws trees top-down for you too.
    pub fn pretty_print(&self) {
        fn show(node: &Option<Box<BstNode>>, level: usize) {
            if let Some(n) = node {
                show(&n.right, level + 1);
                let short: String = n.word.chars().take(10).collect();
                println!("{}{}({})", "    ".repeat(level), short, n.count);
                show(&n.left, level + 1);
            }
        }
        show(&self.root, 0);
    }

    // ── YOUR CODE ────────────────────────────────────────────────────────────
    //
    // Each public method calls a recursive helper that takes a NODE instead of
    // `self`. That's because Rust won't let you borrow `self` and `self.root`
    // mutably at the same time, so the helpers are "associated functions",
    // called like `Self::insert_recursive(...)`:
    // https://doc.rust-lang.org/book/ch05-03-method-syntax.html#associated-functions

    /// Insert a word. If it is already in the tree, add 1 to its count instead.
    ///
    /// Example: insert("cat"), insert("ant"), insert("cat")
    ///          → two nodes, cat has count 2, size() is 2
    pub fn insert(&mut self, word: &str) {
        // TODO: call the helper on the root. If it made a new node, add 1 to self.size.
        //   if Self::insert_recursive(&mut self.root, word) { ... }
        todo!()
    }

    /// Recursive helper for insert. Returns true if it created a new node.
    ///
    /// Hint: `match node { None => ..., Some(current) => ... }`
    ///   None          → the spot is empty: put a new node here
    ///                   (*node = Some(Box::new(BstNode::new(word)))) and return true
    ///   Some(current) → compare with `word.cmp(&current.word)`, which gives
    ///                   Ordering::Less, Ordering::Greater or Ordering::Equal:
    ///                   Less → recurse on &mut current.left, Greater → right,
    ///                   Equal → add 1 to current.count and return false
    /// Ordering: https://doc.rust-lang.org/std/cmp/enum.Ordering.html
    fn insert_recursive(node: &mut Option<Box<BstNode>>, word: &str) -> bool {
        todo!()
    }

    /// Return how many times `word` was inserted (0 if it isn't in the tree).
    pub fn search(&self, word: &str) -> usize {
        // TODO: return Self::search_recursive(&self.root, word)
        todo!()
    }

    /// Recursive helper for search. Same shape as insert_recursive, but it only
    /// reads the tree, so it takes `&Option<...>` (not `&mut`): recurse with
    /// `&current.left`, not `&mut current.left`.
    ///   None → 0      Some(current) → go left, go right, or return current.count
    fn search_recursive(node: &Option<Box<BstNode>>, word: &str) -> usize {
        todo!()
    }

    /// Every (word, count) pair in alphabetical order.
    ///
    /// Example: after inserting dog, cat, fox, ant
    ///          → [("ant", 1), ("cat", 1), ("dog", 1), ("fox", 1)]
    pub fn inorder(&self) -> Vec<(String, usize)> {
        let mut result = Vec::new();
        // TODO: Self::inorder_recursive(&self.root, &mut result);
        result
    }

    /// Recursive helper for inorder: left subtree, then this node, then right.
    /// Use `if let Some(current) = node { ... }` to skip empty spots:
    /// https://doc.rust-lang.org/book/ch06-03-if-let.html
    /// To push this node, copy its word: result.push((current.word.clone(), current.count))
    fn inorder_recursive(node: &Option<Box<BstNode>>, result: &mut Vec<(String, usize)>) {
        todo!()
    }

    /// Height = number of edges on the longest path from the root down.
    /// An empty tree has height -1 (that's why this returns i32, not usize);
    /// a single node has height 0.
    pub fn height(&self) -> i32 {
        // TODO: return Self::height_recursive(&self.root)
        todo!()
    }

    /// Recursive helper for height.
    ///   None → -1      Some(current) → 1 + the larger of the two subtree heights
    /// The larger of two numbers: a.max(b)  https://doc.rust-lang.org/std/cmp/trait.Ord.html#method.max
    fn height_recursive(node: &Option<Box<BstNode>>) -> i32 {
        todo!()
    }

    /// The n most frequent words: top_n of this tree's inorder() pairs.
    /// top_n (below) is a plain function, not a method: call it as `top_n(...)`.
    pub fn most_frequent(&self, n: usize) -> Vec<(String, usize)> {
        // TODO: one line, using two functions you already wrote
        todo!()
    }
}

/// Return the n pairs with the biggest counts, biggest first.
/// Words with the same count keep their order (pairs arrive alphabetical, so
/// ties stay alphabetical). If there are fewer than n pairs, return them all.
///
/// Example: top_n(vec![("ant",1), ("cat",4), ("dog",3)], 2) → [("cat",4), ("dog",3)]
///
/// Hint: `pairs` is yours to change (it's `mut`). Sort it by count, biggest
/// first, then cut it down to n. sort_by keeps ties in order:
///   sort_by:  https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by
///   truncate: https://doc.rust-lang.org/std/vec/struct.Vec.html#method.truncate
/// A tuple's second item is `.1`, so compare counts with `b.1.cmp(&a.1)`.
pub fn top_n(mut pairs: Vec<(String, usize)>, n: usize) -> Vec<(String, usize)> {
    todo!()
}

// ── Pre-written: signature check ─────────────────────────────────────────────
// The tests call your functions exactly as declared above. If the compiler
// points HERE, one of the `fn` lines above was changed: change it back.
#[allow(dead_code)]
fn signature_check() {
    let _: fn(&mut Bst, &str) = Bst::insert;
    let _: fn(&Bst, &str) -> usize = Bst::search;
    let _: fn(&Bst) -> Vec<(String, usize)> = Bst::inorder;
    let _: fn(&Bst) -> i32 = Bst::height;
    let _: fn(&Bst, usize) -> Vec<(String, usize)> = Bst::most_frequent;
    let _: fn(Vec<(String, usize)>, usize) -> Vec<(String, usize)> = top_n;
}
