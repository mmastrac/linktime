use link_section::{in_section, section, TypedMovableSection};

#[section(movable, unsafe, name = image_records)]
static VALUES: TypedMovableSection<u32>;

#[in_section(unsafe, name = image_records, type = movable)]
static TWO: u32 = 2;

#[in_section(unsafe, name = image_records, type = movable)]
static ONE: u32 = 1;

#[section(movable)]
static EMPTY: TypedMovableSection<u32>;

#[no_mangle]
pub extern "C" fn check_library() {
    // The executable has a different section with the same name.
    assert_eq!(VALUES.len(), 2);
    unsafe { VALUES.sort_unstable() };
    assert_eq!(VALUES.as_slice(), &[1, 2]);
    assert_eq!((*ONE, *TWO), (1, 2));
    assert!(EMPTY.is_empty());
    assert!(unsafe { EMPTY.as_mut_backrefs() }.is_empty());
}
