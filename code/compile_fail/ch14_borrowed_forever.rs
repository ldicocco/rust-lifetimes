// harness: compile-fail E0502
//! `&'text mut self` in `impl<'text> WordSet<'text>` borrows the set mutably for
//! `'text`, which lasts as long as the set is used: after the first call, the
//! set can never be used again.

use std::collections::BTreeSet;

// ANCHOR: forever
pub struct WordSet<'text> {
    words: BTreeSet<&'text str>,
}

impl<'text> WordSet<'text> {
    pub fn new() -> Self {
        WordSet {
            words: BTreeSet::new(),
        }
    }

    pub fn add_all(&'text mut self, text: &'text str) {
        self.words.extend(text.split_whitespace());
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }
}

pub fn caller() -> usize {
    let text = String::from("the cat saw the dog");
    let mut set = WordSet::new();
    set.add_all(&text);
    set.len() // the set is still borrowed by `add_all`
}
// ANCHOR_END: forever
