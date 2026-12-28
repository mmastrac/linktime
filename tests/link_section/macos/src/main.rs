use link_section::{in_section, section, TypedSection};

#[section(typed, unsafe, name = image_records)]
static VALUES: TypedSection<u32>;

#[in_section(unsafe, name = image_records, type = typed)]
const _: u32 = 42;

unsafe extern "C" {
    fn check_library();
}

fn main() {
    assert_eq!(VALUES.as_slice(), &[42]);
    unsafe { check_library() };
    assert_eq!(VALUES.as_slice(), &[42]);
    println!("OK");
}
