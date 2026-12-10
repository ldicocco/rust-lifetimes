// harness: compile-fail E0515
//! Constant promotion does not apply to a constant with a destructor, such as a
//! `String`, or with interior mutability, such as a `Cell`. And rustc never
//! promotes a function call, not even a call to a `const fn`.

use std::cell::Cell;

// ANCHOR: not_promoted
const EMPTY: String = String::new();
const COUNTER: Cell<u32> = Cell::new(0);

pub fn empty_name() -> &'static String {
    &EMPTY // `String` has a destructor: not promoted
}

pub fn counter() -> &'static Cell<u32> {
    &COUNTER // interior mutability: not promoted
}
// ANCHOR_END: not_promoted

// ANCHOR: call
const fn answer() -> u32 {
    42
}

pub fn answer_ref() -> &'static u32 {
    &answer() // a function call: not promoted, although `answer` is a `const fn`
}
// ANCHOR_END: call
