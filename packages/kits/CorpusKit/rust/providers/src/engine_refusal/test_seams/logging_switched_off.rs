//! Test seam for the private `OS_ACTIVITY_MODE` fast-path check.

/// Test-only: the private `OS_ACTIVITY_MODE` fast-path check.
pub fn logging_switched_off(mode: Option<&str>) -> bool {
    super::super::logging_switched_off(mode)
}
