//! Reads sections declared in the `sections` rlib.
#![allow(unsafe_code)]

use link_section::in_section;
use sections::{COUNTERS, EMPTY, EMPTY_MOVABLE, EMPTY_MUTABLE, MOVABLE, MOVABLE_LIB, VALUES};

#[in_section(sections::VALUES)]
const _: &'static u64 = {
    static V: u64 = 32;
    &V
};

#[in_section(sections::COUNTERS)]
const _: u32 = 200;

#[in_section(sections::MOVABLE)]
static MOVABLE_APP: u32 = 1;

fn main() {
    assert!(EMPTY.is_empty());
    assert!(EMPTY_MUTABLE.is_empty());
    assert!(EMPTY_MOVABLE.is_empty());
    // Read the backref bounds explicitly: `sort_unstable` returns early for
    // fewer than two items without touching them, and unread bounds could be
    // dropped by LTO, leaving the backref section's symbols unchecked.
    assert!(unsafe { EMPTY_MOVABLE.as_mut_backrefs() }.is_empty());
    unsafe { EMPTY_MOVABLE.sort_unstable() };
    println!("EMPTY: {} {} {}", EMPTY.len(), EMPTY_MUTABLE.len(), EMPTY_MOVABLE.len());

    // Dereference the pointer-valued records, not just count them.
    let mut values: Vec<u64> = VALUES.as_slice().iter().map(|v| **v).collect();
    values.sort_unstable();
    println!("VALUES: {values:?}");

    // Writable records must still be writable.
    let counters = unsafe { COUNTERS.as_mut_slice() };
    for c in counters.iter_mut() {
        *c += 1;
    }
    counters.sort_unstable();
    println!("COUNTERS: {:?}", COUNTERS.as_slice());

    unsafe { MOVABLE.sort_unstable() };
    println!("MOVABLE: {:?} lib={} app={}", MOVABLE.as_slice(), *MOVABLE_LIB, *MOVABLE_APP);
}
