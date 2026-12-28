//! Apple platform: look up sections in the Mach-O image that declares them.

#[doc(hidden)]
#[macro_export]
macro_rules! __get_section_apple {
    (movable, name=$name:tt, type=$generic_ty:ty) => {
        $crate::__support::MovableBounds::new(
            $crate::__get_section_apple!(@bounds item $name),
            $crate::__get_section_apple!(@bounds backref $name),
        )
    };
    ($section_type:ident, name=$name:tt, type=$generic_ty:ty) => {
        $crate::__get_section_apple!(@bounds item $name)
    };
    (@bounds $kind:ident $name:tt) => {
        $crate::__support::Bounds::new(
            $crate::__support::section_name!(string $kind data lookup $name)
        )
    };
}

pub use crate::__get_section_apple as get_section;

#[cfg(target_vendor = "apple")]
pub use mach_o::{macos_find_section, Bounds};

#[cfg(target_vendor = "apple")]
mod mach_o {
    use super::{is_valid_section_name, write_bytes, MAX_LENGTH};
    use crate::platform::SectionRange;
    use core::ffi::{c_char, c_ulong, c_void};

    unsafe extern "C" {
        static __dso_handle: u8;
        fn getsectiondata(
            header: *const c_void,
            segment: *const c_char,
            section: *const c_char,
            size: *mut c_ulong,
        ) -> *const u8;
    }

    /// Look up a bare section name in the current Mach-O image's `__DATA` segment.
    /// Returns the loaded address and size in bytes, or `None` for missing or
    /// invalid names.
    pub fn macos_find_section(name: &str) -> Option<(*const u8, usize)> {
        Bounds::new(name).find_section()
    }

    /// A section name and the Mach-O header of its owning image.
    pub struct Bounds {
        header: *const c_void,
        name: [u8; MAX_LENGTH + 1],
    }

    impl Bounds {
        /// Capture the image at the section declaration, even if the lookup
        /// code itself is in a different library.
        pub const fn new(section: &str) -> Self {
            // Mach-O permits all 16 bytes of the name to be occupied.
            let mut name = [0; MAX_LENGTH + 1];
            if is_valid_section_name(section) {
                write_bytes(&mut name, 0, section.as_bytes());
            }
            // On Darwin the address of __dso_handle is the image's Mach header.
            // Miri cannot resolve linker-defined statics.
            let header = if cfg!(miri) {
                core::ptr::null()
            } else {
                (&raw const __dso_handle).cast()
            };
            Self { header, name }
        }

        /// Find the data and byte size of this image's named __DATA section.
        fn find_section(&self) -> Option<(*const u8, usize)> {
            if self.header.is_null() || self.name[0] == 0 {
                return None;
            }
            let mut size = 0;
            // SAFETY: the header belongs to this loaded image, both names are
            // NUL-terminated and size is writable. The result already includes
            // the image slide.
            let data = unsafe {
                getsectiondata(
                    self.header,
                    c"__DATA".as_ptr(),
                    self.name.as_ptr().cast(),
                    &mut size,
                )
            };
            (!data.is_null()).then_some((data, size as usize))
        }

        /// Missing sections have no submitted items.
        pub fn range(&self) -> SectionRange {
            let (start, size) = self.find_section().unwrap_or((core::ptr::null(), 0));
            SectionRange::new(start.cast(), start.wrapping_add(size).cast())
        }
    }
}

#[cfg(all(test, target_vendor = "apple", not(miri)))]
#[test]
fn find_section_by_name() {
    #[used]
    #[link_section = "__DATA,sixteen_byte_key,regular,no_dead_strip"]
    static ITEM: u32 = 42;

    assert_eq!(
        macos_find_section("sixteen_byte_key"),
        Some(((&raw const ITEM).cast(), core::mem::size_of_val(&ITEM)))
    );
    assert_eq!(macos_find_section("sixteen_byte_keyX"), None);
    assert_eq!(macos_find_section("__data\0x"), None);
    assert_eq!(macos_find_section("missing"), None);
}

crate::__def_section_name! {
    __section_name_apple,
    {
        data bare =>    ("__DATA,") __ ();
        code bare =>    ("__TEXT,") __ ();
        data section => ("__DATA,") __ (",regular,no_dead_strip");
        code section => ("__TEXT,") __ (",regular,pure_instructions");
        data lookup =>  ("") __ ();
    }
    AUXILIARY = "_";
    REFS = "_r_";
    // We use base63 for hashes. 8 characters yields 248,155,780,267,521
    // possible values. This gives us space for 5,045,539 hashes (which are
    // built on the section's raw name, location information and a hash of the
    // source text) before we have a 5% chance of collision.
    MAX_LENGTH = 16;
    HASH_LENGTH = 8;
    VALID_SECTION_CHARS = "_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
}

const fn find_byte(bytes: &[u8], byte: u8) -> Option<usize> {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == byte {
            return Some(i);
        }
        i += 1;
    }
    None
}

const fn write_bytes<const N: usize>(out: &mut [u8; N], mut pos: usize, bytes: &[u8]) -> usize {
    let mut i = 0;
    while i < bytes.len() {
        out[pos] = bytes[i];
        pos += 1;
        i += 1;
    }
    pos
}

const fn panic_invalid_apple_section_name(name: &str, reason: &'static str) -> ! {
    const PREFIX: &str = "link-section: invalid section name `";
    const SUFFIX: &str = "`: ";
    let mut out = [b' '; 1024];
    let mut pos = 0;
    pos = write_bytes(&mut out, pos, PREFIX.as_bytes());
    pos = write_bytes(&mut out, pos, name.as_bytes());
    pos = write_bytes(&mut out, pos, SUFFIX.as_bytes());
    write_bytes(&mut out, pos, reason.as_bytes());
    let msg = match core::str::from_utf8(&out) {
        Ok(s) => s,
        Err(_) => reason,
    };
    let msg = msg.trim_ascii();
    panic!("{}", msg);
}

pub(crate) const fn validate_apple_section_name(name: &str) {
    match validate_apple_section_name_res(name) {
        Ok(()) => {}
        Err(reason) => panic_invalid_apple_section_name(name, reason),
    }
}

const fn validate_apple_section_name_res(name: &str) -> Result<(), &'static str> {
    let bytes = name.as_bytes();
    let comma = match find_byte(bytes, b',') {
        Some(i) => i,
        None => return Err("section name must contain a comma"),
    };
    if comma == 0 {
        return Err("section name must have a segment before the comma");
    }

    let mut i = comma + 1;
    if i >= bytes.len() {
        return Err("section name must not be empty");
    }
    let mut section_len = 0;
    while i < bytes.len() {
        if bytes[i] == b',' {
            break;
        }
        if !is_valid_section_char(bytes[i]) {
            return Err("section name contains invalid character(s)");
        }
        section_len += 1;
        i += 1;
    }
    if section_len == 0 {
        return Err("Mach-O section name must not be empty");
    }
    if section_len > MAX_LENGTH {
        if cfg!(feature = "proc_macro") {
            // `hash!` shortens linker section names; const metadata keeps the raw name.
            return Ok(());
        }
        return Err("Mach-O section name must be 1 to 16 characters");
    }
    Ok(())
}
