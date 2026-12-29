//! Closing the restrict's opened key, once, when it is dropped.

use super::super::ffi::RegCloseKey;
use super::OpenRegistryKey;

impl Drop for OpenRegistryKey {
    fn drop(&mut self) {
        // SAFETY: `key` is the key `open_no_follow` opened, and it is closed
        // only here. A failed close undoes nothing already done, so its status
        // is not read.
        unsafe {
            RegCloseKey(self.key);
        }
    }
}
