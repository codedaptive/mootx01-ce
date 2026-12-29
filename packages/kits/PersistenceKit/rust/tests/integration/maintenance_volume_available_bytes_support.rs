#![cfg(feature = "test-support")]
use std::ffi::CString;

pub(crate) fn statvfs_total_bytes(dir_bytes: &[u8]) -> i128 {
    let dir_cstring = CString::new(dir_bytes).unwrap();
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::statvfs(dir_cstring.as_ptr(), &mut stat) }, 0);
    i128::from(stat.f_blocks) * i128::from(stat.f_frsize)
}
