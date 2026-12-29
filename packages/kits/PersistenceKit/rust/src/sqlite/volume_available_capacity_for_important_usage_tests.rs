// codechi:test zut
use super::*;

#[path = "volume_available_capacity_for_important_usage_tests/support.rs"]
mod support;
use support::*;

#[test]
fn important_usage_capacity_with_rows() {
    let rows = [
        ("negative SInt64", Input::SInt64(-5), 1, false, Some(-5)),
        ("minimum SInt32", Input::SInt32(i32::MIN), 1, false, Some(-2147483648)),
        ("maximum SInt64", Input::SInt64(i64::MAX), 1, true, Some(9223372036854775807)),
        ("out of range Float64", Input::Float64(1.0e20), 1, false, Some(9223372036854775807)),
        ("non-number", Input::Boolean, 1, false, None),
        ("failed copy with value", Input::SInt64(i64::MAX), 0, true, None),
        ("successful copy with null", Input::Null, 1, false, None),
    ];
    let copy: CopyResourceProperty = copy_property;
    for (name, input, result, counted, expected) in rows {
        unsafe {
            let number = matches!(input, Input::SInt64(_) | Input::SInt32(_) | Input::Float64(_));
            let value = match &input {
                Input::SInt64(v) => CFNumberCreate(ptr::null(), CF_NUMBER_SINT64_TYPE, (v as *const i64).cast()),
                Input::SInt32(v) => CFNumberCreate(ptr::null(), CF_NUMBER_SINT32_TYPE, (v as *const i32).cast()),
                Input::Float64(v) => CFNumberCreate(ptr::null(), CF_NUMBER_FLOAT64_TYPE, (v as *const f64).cast()),
                Input::Boolean => kCFBooleanTrue,
                Input::Null => ptr::null(),
            };
            if number {
                assert!(!value.is_null(), "{name}: CFNumberCreate");
                CFRetain(value);
            } else if !value.is_null() {
                CFRetain(value);
            }
            COPY_STATE.with(|state| *state.borrow_mut() = (value, result, Vec::new()));
            let actual = important_usage_capacity_with(Path::new("/nonexistent/important-usage-boundary"), copy);
            assert_eq!(actual, expected, "{name}: capacity");
            COPY_STATE.with(|state| {
                assert_eq!(state.borrow().2, vec![kCFURLVolumeAvailableCapacityForImportantUsageKey], "{name}: key");
            });
            if counted {
                assert_eq!(CFGetRetainCount(value), 1, "{name}: retain count");
            }
            if number {
                CFRelease(value);
            }
        }
    }
}
