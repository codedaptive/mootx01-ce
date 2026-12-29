use crate::ServingProfile;

pub fn is_first_party_target(target: &str, profile: &ServingProfile) -> bool {
    let base = profile.request_path.as_str();
    target
        .strip_prefix(base)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/') || rest.starts_with('?'))
}
