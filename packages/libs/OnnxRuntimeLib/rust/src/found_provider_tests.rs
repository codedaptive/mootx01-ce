// codechi:test zut
use std::ffi::c_void;
use std::ptr::{self, NonNull};

use super::found_provider;

#[test]
fn found_provider_fails_on_a_failure_hresult_and_is_absent_only_for_a_null_success() {
    let handle = NonNull::<c_void>::dangling().as_ptr();
    let rows = [
        (-2147024894, ptr::null_mut(), Err(-2147024894)),
        (-2147024894, handle, Err(-2147024894)),
        (-2147467259, ptr::null_mut(), Err(-2147467259)),
        (-2147467259, handle, Err(-2147467259)),
        (0, ptr::null_mut(), Ok(None)),
        (1, ptr::null_mut(), Ok(None)),
        (0, handle, Ok(Some(handle))),
        (1, handle, Ok(Some(handle))),
    ];
    for (hresult, provider, expected) in rows {
        assert_eq!(found_provider(hresult, provider), expected, "hresult {hresult}, provider {provider:?}");
    }
}
