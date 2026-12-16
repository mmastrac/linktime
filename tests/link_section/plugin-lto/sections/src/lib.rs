//! Sections declared in an rlib, read from the binary that links it.

use link_section::{in_section, section, TypedMovableSection, TypedMutableSection, TypedSection};

/// Live (read by the binary) but never submitted to.
#[section(typed)]
pub static EMPTY: TypedSection<u64>;

/// Live but never submitted to.
#[section(mutable)]
pub static EMPTY_MUTABLE: TypedMutableSection<u32>;

/// Live but never submitted to (value and backref bounds both empty).
#[section(movable)]
pub static EMPTY_MOVABLE: TypedMovableSection<u32>;

/// Pointer-valued records submitted from this crate and from the binary.
#[section(typed)]
pub static VALUES: TypedSection<&'static u64>;

/// Writable records submitted from this crate and from the binary.
#[section(mutable)]
pub static COUNTERS: TypedMutableSection<u32>;

/// Movable records submitted from this crate and from the binary.
#[section(movable)]
pub static MOVABLE: TypedMovableSection<u32>;

#[in_section(VALUES)]
const _: &'static u64 = {
    static V: u64 = 10;
    &V
};

#[in_section(COUNTERS)]
const _: u32 = 100;

#[in_section(MOVABLE)]
pub static MOVABLE_LIB: u32 = 3;
