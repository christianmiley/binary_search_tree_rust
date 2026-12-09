# Binary Search Tree: Word Frequency Analyzer (Rust)
## CS 3A Data Structures — Unit 2 Final Assignment

---

## Getting Started

You need Rust installed (`cargo --version` should print a version). If it isn't, install it from [rustup.rs](https://rustup.rs/). No extra crates are needed.

```
git clone <this repository's URL>
cd binary_search_tree_rust
cargo run --bin test_runner
```

The first build takes a little while; later runs are quick. Open the folder in VS Code with the **rust-analyzer** extension so you see errors as you type.

You work in **`src/bst.rs`**. That is the only file you need to edit for the main assignment.

---

## Background

You've now built a hash table from scratch — a data structure optimized for fast lookup by sacrificing order. Now meet its counterpart: the **Binary Search Tree (BST)**, a structure that gives you fast lookup *and* sorted order at the same time.

A BST is a tree where every node follows one rule:

> All nodes in the **left** subtree have values **less than** this node.
> All nodes in the **right** subtree have values **greater than** this node.

This one rule, applied recursively throughout the tree, means that searching works exactly like binary search on a sorted list — cutting the remaining possibilities in half at every step.

---

## The Structure

Each node holds a **word**, a **count** (how many times that word was inserted), and links to a left and right child:

```
        dog (1)
       /       \
    cat (1)   fox (1)
    /    \
 ant (1) cow (1)
```

If you insert `"dog"` again, its count becomes 2 — no new node is created.

In Rust, a link to a child is an `Option<Box<BstNode>>`:

- `None` means there is no child there.
- `Some(boxed_node)` holds the child. The [`Box`](https://doc.rust-lang.org/book/ch15-01-box.html) puts the child on the heap, which a struct needs in order to contain more of itself.

---

## The Magic: In-Order Traversal

The BST property guarantees something remarkable: if you visit nodes **left → current → right** recursively (called *in-order traversal*), you always visit them in sorted order.

For the tree above, in-order gives: `ant, cat, cow, dog, fox`

That means inserting a thousand unsorted words and then calling `inorder()` gives you a sorted word frequency report — for free, as a side effect of the structure.

---

## Your Task

Replace each `todo!()` in `src/bst.rs`. `BstNode`, `load_text()`, `size()` and `pretty_print()` are already written for you.

| Function | Description |
|---|---|
| `insert(word)` + `insert_recursive` | Add word; increment count if already present |
| `search(word)` + `search_recursive` | Return the count for a word (0 if not found) |
| `inorder()` + `inorder_recursive` | Return sorted `(word, count)` pairs |
| `height()` + `height_recursive` | Return the height of the tree (-1 when empty) |
| `top_n(pairs, n)` | The n pairs with the biggest counts |
| `most_frequent(n)` | `top_n` of the tree's `inorder()` pairs |

**Bonus** (in `src/bst_bonus.rs`): `preorder()` and `postorder()`.

---

## Recursion Pattern

Every BST method follows the same recursive pattern, written with [`match`](https://doc.rust-lang.org/book/ch06-02-match.html):

```rust
fn do_something_recursive(node: &Option<Box<BstNode>>, word: &str) -> usize {
    match node {
        // Base case: fallen off the tree
        None => 0,
        // Recursive cases: go left or right based on comparison
        Some(current) => match word.cmp(&current.word) {
            Ordering::Less => Self::do_something_recursive(&current.left, word),
            Ordering::Greater => Self::do_something_recursive(&current.right, word),
            Ordering::Equal => current.count, // Found it — do the thing
        },
    }
}
```

The public method (`search`, etc.) calls its helper starting at `&self.root`.

**Why `Self::helper(...)` and not `self.helper(...)`?** The helpers take a node, not `self`. Rust won't let `insert` borrow `self` and `self.root` mutably at the same time, so the helpers are [associated functions](https://doc.rust-lang.org/book/ch05-03-method-syntax.html#associated-functions). `insert_recursive` gets `&mut` (it changes the tree); the others get `&` (they only read it). See [references and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).

---

## File Structure

```
src/bst.rs         ← You work here
src/bst_bonus.rs   ← Optional bonus
src/main.rs        ← Quick demo (cargo run)
src/bin/           ← test_runner and explore programs (no need to edit)
src/checks/        ← The tests, experiments and drawings (no need to edit)
explorer/          ← The explorer web page
texts/             ← Real texts for the word frequency analysis
    gadsby.txt         a 50,000-word novel written without the letter "e"
    gettysburg.txt
    magnacarta.txt
    raven.txt
```

---

## Suggested Order

The unit tests build their own trees, so each function can be tested on its own — you can start anywhere. This order is the smoothest:

1. **`insert` + `insert_recursive`.** The most important one; it returns `true` when it creates a new node, so `insert` knows when to add 1 to `size`.
2. **`search` + `search_recursive`.** The same shape as insert, but read-only.
3. **`inorder` + `inorder_recursive`.** Left → push → right. Watch your words come out alphabetical.
4. **`height` + `height_recursive`.** An empty tree has height `-1`, which is why it returns `i32`, not `usize`.
5. **`top_n`, then `most_frequent`.** Sort by count, biggest first, and keep n. Words with the same count stay in alphabetical order.

---

## Testing

**The compiler checks your code first.** If `src/bst.rs` doesn't compile, nothing runs until you fix it. Rust's error messages are unusually helpful: read the whole message, including the `help:` lines. Every `todo!()` you haven't replaced yet still compiles; at run time it reports "not implemented yet".

Run `cargo run` at any time for a quick demo on a small sentence.

Run `cargo run --bin test_runner` for the full guided suite. It pauses between stages; press **Enter** to continue or type **q** to stop.

1. **Isolated method correctness** — one test group per function, each using its own hand-built tree
2. **Integration** — your real functions working together
3. **Watch your tree grow** — your `insert()` builds a tree one word at a time, drawn top-down
4. **Sorted vs. shuffled** — the same words in different orders: drawings, a prediction, a stopwatch, and a crash test
5. **Real texts** — word frequency charts, and how each text's tree is shaped
6. **Interactive explorer** — opens a web page where you can build trees and explore the ones your code built

Stages 2–6 unlock once every group in stage 1 passes. At the end you can choose to run the bonus tests. To run every stage without stopping, use `cargo run --bin test_runner -- --no-pause`.

The tests run your code in a separate process, so even a crash can't stop them. An endless recursion causes a *stack overflow*, and the tests report it for the case that caused it, then carry on with the rest.

Stage 4 is worth pausing on. When 15 words inserted alphabetically make a tree 14 levels tall, ask yourself: why? What does that tree look like? Then watch what a sorted tree does to the stack.

### The explorer

`cargo run --bin explore` rebuilds the explorer from your latest code and opens it in your browser (or open `explorer/bst_explorer.html` yourself). It has three parts:

- **Word Frequency BSTs:** the tree your `insert()` built from each real text. Hover or click its shape to see any word and the path a search takes to reach it, or click one of the top words to find it. Click the Height tile to highlight the deepest branch (look for the warning sign on gadsby.txt).
- **Why so deep? Build a tree:** choose how many keys and how sorted they are, drag the numbers to change the insertion order, and click any node to watch a search find it. The chart below shows how height grows as the keys get more sorted.
- **What shape costs:** your `insert()` building the same words sorted, nearly sorted and shuffled, from 15 words up to 6,400, plus the crash test.

---

## Saving Your Progress with Git

Commit each time a function's test group passes, so you have a record of your progress and a safe point to return to:

```
git add src/bst.rs
git commit -m "insert passes its tests"
git push
```

---

## Complexity Reference

For a BST with `n` nodes:

| Operation | Average case | Worst case (sorted input) |
|---|---|---|
| Insert | O(log n) | O(n) |
| Search | O(log n) | O(n) |
| In-order traversal | O(n) | O(n) |
| Height | O(n) | O(n) |

The worst case occurs when input is inserted in sorted order — the tree degenerates into a linked list. The experiment in stage 4 makes this concrete.

---

## Concept Check Questions

Think through these as you implement:

1. Why does in-order traversal produce sorted output? Trace through a small example by hand to convince yourself.

2. What happens to tree height if you insert 10 words in alphabetical order? In reverse alphabetical order? In random order?

3. Your hash table had O(1) average lookup. BST has O(log n) average. When would you prefer a BST over a hash table?

4. If you call `most_frequent(1)` on a text, do you always get the most *meaningful* word? What's usually at the top, and how might you fix that? (Check what tops `gadsby.txt`, and why.)

5. In the explorer, look at `gadsby.txt`'s tree and hover its deepest part. Which words are down there, and why did *those* words form a chain? (Hint: how do they appear in the book?)

6. The crash test in stage 4 overflowed the stack, but a shuffled tree of the same words would not. Why does the *shape* of the tree decide how much stack a recursive `insert` needs? How could you write `insert` so that it never overflows?

7. *(Bonus)* In what order would you need to insert words into a BST to guarantee a perfectly balanced tree?
