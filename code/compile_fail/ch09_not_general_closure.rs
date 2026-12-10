// harness: compile-fail "implementation of `Fn` is not general enough"
//! A closure written with an unannotated parameter and no expected `Fn` bound
//! gets one specific lifetime for it, not a higher-ranked signature.

fn call_on_local<F: Fn(&str) -> usize>(f: F) -> usize {
    f(&String::from("local"))
}

// ANCHOR: caller
pub fn caller() -> usize {
    let count = |s| str::len(s);
    call_on_local(count)
}
// ANCHOR_END: caller
