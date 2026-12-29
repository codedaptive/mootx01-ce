//! The registry and random-source calls the key custody needs, declared
//! by hand so the crate takes no Windows bindings crate (K-10, SPEC § 3).
//! The owner-only access list the backup subkey is created with is built
//! under `owner_only_file/windows/` (`OwnerOnlyAttributes`).

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt as _;

/// `HKEY` is a pointer-sized handle.
type Hkey = isize;

/// `HKEY_CURRENT_USER` is `(HKEY)(ULONG_PTR)(LONG)0x80000001`: the 32-bit
/// value is SIGN-extended to pointer width, so on 64-bit Windows the
/// handle is 0xFFFF_FFFF_8000_0001. Zero-extending would name no hive.
const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as i32 as isize;
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_OPTION_NON_VOLATILE: u32 = 0;
const REG_BINARY: u32 = 3;
const ERROR_SUCCESS: i32 = 0;
const ERROR_FILE_NOT_FOUND: i32 = 2;

#[link(name = "advapi32")]
extern "system" {
    #[link_name = "SystemFunction036"]
    fn RtlGenRandom(random_buffer: *mut u8, random_buffer_length: u32) -> u8;
    fn RegCreateKeyExW(
        hkey: Hkey,
        sub_key: *const u16,
        reserved: u32,
        class: *mut u16,
        options: u32,
        sam_desired: u32,
        security_attributes: *const c_void,
        result: *mut Hkey,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: u32,
        value_type: u32,
        data: *const u8,
        data_len: u32,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: *mut u32,
        value_type: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: Hkey, value_name: *const u16) -> i32;
    fn RegCloseKey(hkey: Hkey) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

mod rtl_gen_random;
pub(super) use rtl_gen_random::rtl_gen_random;

mod open_key;
use open_key::open;

mod registry_read;
pub(super) use registry_read::registry_read;

mod registry_write;
pub(super) use registry_write::registry_write;

mod registry_delete;
pub(super) use registry_delete::registry_delete;
