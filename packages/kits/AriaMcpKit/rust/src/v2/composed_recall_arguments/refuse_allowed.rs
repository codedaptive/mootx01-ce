use crate::v2::codec::V2InvalidArgument;

use super::refuse::refuse;

pub(super) fn refuse_allowed(path: &str, message: &str, allowed: &[&str]) -> V2InvalidArgument {
    refuse(path, message).allowed(allowed.iter().map(|value| (*value).to_owned()))
}
