//! ============================================================================
//!  bst_bonus.rs  —  Bonus: two more traversals                      (OPTIONAL)
//! ============================================================================
//!
//!  Finished bst.rs? Every node can be "visited" at one of three moments:
//!
//!    Inorder   (LEFT → NODE → RIGHT)   alphabetical order (you wrote this one)
//!    Preorder  (NODE → LEFT → RIGHT)   root first: inserting words in this order
//!                                      rebuilds the exact same tree shape
//!    Postorder (LEFT → RIGHT → NODE)   root last: children before their parent
//!
//!               dog          inorder:   ant, cat, dog, fox
//!              /   \         preorder:  dog, cat, ant, fox
//!            cat   fox       postorder: ant, cat, fox, dog
//!            /
//!          ant
//!
//!  Fill in the two helpers below; each is your inorder helper with one line
//!  moved. These methods are added to the same `Bst` type from bst.rs: Rust lets
//!  one type have `impl` blocks in more than one file.
//!
//!  Check: cargo run --bin test_runner   (answer y at the end for the bonus tests)
//! ============================================================================

#![allow(unused_variables)] // hides warnings about unused variables while the todo!()s are still here

use crate::bst::{Bst, BstNode};

impl Bst {
    /// (word, count) pairs in preorder: node, then left subtree, then right.
    pub fn preorder(&self) -> Vec<(String, usize)> {
        let mut result = Vec::new();
        Self::preorder_recursive(&self.root, &mut result);
        result
    }

    /// (word, count) pairs in postorder: left subtree, then right, then node.
    pub fn postorder(&self) -> Vec<(String, usize)> {
        let mut result = Vec::new();
        Self::postorder_recursive(&self.root, &mut result);
        result
    }

    fn preorder_recursive(node: &Option<Box<BstNode>>, result: &mut Vec<(String, usize)>) {
        todo!()
    }

    fn postorder_recursive(node: &Option<Box<BstNode>>, result: &mut Vec<(String, usize)>) {
        todo!()
    }
}
