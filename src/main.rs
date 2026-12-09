//! Quick demo: `cargo run`
//!
//! Builds a small tree from a sentence and prints what your methods return.
//! Until a method is written, its `todo!()` stops the program with
//! "not yet implemented" and points at the line. For the full guided tests,
//! run `cargo run --bin test_runner`.

use binary_search_tree::bst::Bst;

fn main() {
    println!("==================================================");
    println!("  Quick BST demo");
    println!("==================================================");

    let words = [
        "the", "quick", "brown", "fox", "jumps", "over", "the", "lazy", "dog", "the", "fox", "and",
        "the", "dog",
    ];

    let mut tree = Bst::new();
    for w in words {
        tree.insert(w);
    }
    println!(
        "\nInserted {} words ({} unique)\n",
        words.len(),
        tree.size()
    );

    println!("── Tree structure (pretty print, sideways) ──");
    tree.pretty_print();

    println!("\n── Search ──");
    for w in ["the", "fox", "cat"] {
        println!("  search({w:?}) → {}", tree.search(w));
    }

    println!("\n── Inorder traversal (should be alphabetical) ──");
    for (word, count) in tree.inorder() {
        println!("  {word:<12} {} ({count})", "█".repeat(count));
    }

    println!("\n── Tree height: {} ──", tree.height());

    println!("\n── Top 3 most frequent ──");
    for (word, count) in tree.most_frequent(3) {
        println!("  {word}: {count}");
    }
    println!("\n==================================================");
}
