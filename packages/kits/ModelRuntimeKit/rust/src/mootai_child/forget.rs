use super::State;

/// Drop `package_id` from what the child loads and whose memory it reports.
pub(super) fn forget(st: &mut State, package_id: &str) {
    st.packages.remove(package_id);
    st.child_packages.remove(package_id);
    st.memory_owners.retain(|owner| owner != package_id);
}
