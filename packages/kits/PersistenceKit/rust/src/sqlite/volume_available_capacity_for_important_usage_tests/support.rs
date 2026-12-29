use super::*;
use std::cell::RefCell;

pub(super) const CF_NUMBER_SINT32_TYPE: isize = 3;
pub(super) const CF_NUMBER_FLOAT64_TYPE: isize = 6;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub(super) fn CFNumberCreate(allocator: *const c_void, number_type: isize, value: *const c_void) -> *const c_void;
    pub(super) fn CFRetain(value: *const c_void) -> *const c_void;
    pub(super) fn CFGetRetainCount(value: *const c_void) -> isize;
    pub(super) static kCFBooleanTrue: *const c_void;
}

thread_local! {
    pub(super) static COPY_STATE: RefCell<(*const c_void, u8, Vec<*const c_void>)> =
        RefCell::new((ptr::null(), 0, Vec::new()));
}

pub(super) unsafe extern "C" fn copy_property(
    _url: *const c_void,
    key: *const c_void,
    value: *mut *const c_void,
    _error: *mut *const c_void,
) -> u8 {
    COPY_STATE.with(|state| {
        let mut state = state.borrow_mut();
        state.2.push(key);
        *value = state.0;
        state.1
    })
}

pub(super) enum Input {
    SInt64(i64),
    SInt32(i32),
    Float64(f64),
    Boolean,
    Null,
}
