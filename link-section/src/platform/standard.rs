//! Non-WASM, non-Windows, non-Apple: orphan section start/end symbols.

/// On LLVM/GCC platforms we can use orphan sections with _start and _end
/// symbols.
#[doc(hidden)]
#[macro_export]
macro_rules! __get_section_standard {
    (movable, name=$name:tt, type=$generic_ty:ty) => {
        {
            $crate::__weak_section_symbols!(item data $name);
            $crate::__weak_section_symbols!(backref data $name);
            $crate::__support::MovableBounds::new(
                unsafe {
                    $crate::__support::PtrBounds::new(
                        $crate::__address_of_symbol!(item data start $name),
                        $crate::__address_of_symbol!(item data end $name),
                    )
                },
                unsafe {
                    $crate::__support::PtrBounds::new(
                        $crate::__address_of_symbol!(backref data start $name),
                        $crate::__address_of_symbol!(backref data end $name),
                    )
                },
            )
        }
    };
    ($section_type:ident, name=$name:tt, type=$generic_ty:ty) => {
        {
            $crate::__weak_section_symbols!(item data $name);
            unsafe {
                $crate::__support::PtrBounds::new(
                    $crate::__address_of_symbol!(item data start $name),
                    $crate::__address_of_symbol!(item data end $name),
                )
            }
        }
    }
}

/// Make a section's `__start_`/`__stop_` encapsulation symbols resolvable even
/// when nothing was submitted to the section.
///
/// Two mechanisms, because neither is sufficient alone:
///
/// - `.weak` marks the bounds weak in the native object, so a weak undefined
///   reference resolves to null if the linker never synthesizes them.
/// - A zero-byte anchor section with the section's name guarantees the linker
///   sees an input section to synthesize the bounds from. This is required
///   under `-Clinker-plugin-lto`: the bitcode symbol table carries a *strong*
///   undefined reference from the Rust `extern` static (stable Rust cannot
///   declare an `extern_weak` global) alongside the weak one from this module
///   asm, and the linker resolves the pair as strong. With no input section
///   the link fails with `undefined symbol: __start_...`.
///
/// The anchor is `SHF_GNU_RETAIN` (`"R"`): LLD defaults to `-z start-stop-gc`,
/// where a `__start_`/`__stop_` reference does not keep a section alive, so an
/// unretained anchor is collected and the bounds stay undefined. The cost is a
/// zero-byte section header surviving when the collection is unused but its
/// object is linked; current rustc already marks the records themselves
/// retained (`#[used]` on ELF). Rust 1.85 does not, so its records can still be
/// dropped under `-z start-stop-gc`; that is a separate retention issue.
///
/// The anchor is otherwise read-only (`"a"`) so it never widens the output
/// section's permissions; the linker ORs flags across inputs. It uses its own
/// `unique` ID: module asm is assembled before the module's globals, so a
/// generic `.section NAME` here would claim the generic section for that name,
/// and same-module records would inherit the anchor's flags (losing `W`).
#[doc(hidden)]
#[macro_export]
#[cfg(all(not(miri), not(target_os = "aix"), not(target_family = "wasm")))]
macro_rules! __weak_section_symbols {
    // `$ref_or_item` is `item` or `backref`; it both selects the symbol names
    // (via `section_name!`) and names the wrapper module, so the value- and
    // backref-symbol invocations in the `movable` arm don't collide.
    ($ref_or_item:ident $section:ident $name:tt) => {
        mod $ref_or_item {
            ::core::arch::global_asm!(::core::concat!(
                ".weak ",
                $crate::__support::section_name!(string $ref_or_item $section start $name),
                "\n",
                ".weak ",
                $crate::__support::section_name!(string $ref_or_item $section end $name),
                "\n",
                // `%progbits`, not `@progbits`: `@` starts a comment on ARM.
                // The unique ID is far above LLVM's per-module counter.
                ".pushsection ",
                $crate::__support::section_name!(string $ref_or_item $section section $name),
                ",\"aR\",%progbits,unique,4026531840\n",
                ".popsection\n",
            ));
        }
    };
}

/// Declare a section's `__start_`/`__stop_` encapsulation symbols as weak.
///
/// This ensures we can reference them even if the section is empty
#[doc(hidden)]
#[macro_export]
#[cfg(not(all(not(miri), not(target_os = "aix"), not(target_family = "wasm"))))]
macro_rules! __weak_section_symbols {
    ($($args:tt)*) => {};
}

pub use crate::__get_section_standard as get_section;

crate::__def_section_name! {
    __section_name_standard,
    {
        data bare =>    (           "_data" "_link_section_") __ ();
        data section => (           "_data" "_link_section_") __ ();
        data start =>   ("__start_" "_data" "_link_section_") __ ();
        data end =>     ("__stop_"  "_data" "_link_section_") __ ();
        code bare =>    (           "_text" "_link_section_") __ ();
        code section => (           "_text" "_link_section_") __ ();
        code start =>   ("__start_" "_text" "_link_section_") __ ();
        code end =>     ("__stop_"  "_text" "_link_section_") __ ();
    }
    AUXILIARY = "_";
    REFS = "_r_";
    MAX_LENGTH = 64;
    HASH_LENGTH = 10;
    VALID_SECTION_CHARS = "_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
}
